use crate::ui::ColorTheme;
use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "linux", windows, test))]
use std::time::{Duration, Instant};

#[cfg(any(windows, test))]
const BYTES_PER_MB: u64 = 1024 * 1024;
const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceTier {
    Light,
    Standard,
    Heavy,
}

impl std::fmt::Display for ResourceTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceTier::Light => write!(f, "light"),
            ResourceTier::Standard => write!(f, "standard"),
            ResourceTier::Heavy => write!(f, "heavy"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HostProbe {
    pub os: String,
    pub arch: String,
    pub logical_cores: usize,
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub swap_total_mb: u64,
    pub swap_available_mb: u64,
    pub disk_path: String,
    pub disk_free_gb: f64,
    pub tier: ResourceTier,
    pub recommended_build_jobs: usize,
    pub default_concurrent_slots: usize,
    pub default_weight: u32,
}

/// Lightweight, disk-free snapshot of host physical memory, commit headroom,
/// and OS-level memory pressure signals.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostMemorySnapshot {
    pub total_phys_bytes: u64,
    pub avail_phys_bytes: u64,
    pub total_commit_bytes: u64,
    pub avail_commit_bytes: u64,
    pub low_memory_notification: bool,
    pub psi_some_avg10: Option<f64>,
    pub psi_full_avg10: Option<f64>,
    pub psi_some_delta_pct: Option<f64>,
    pub psi_full_delta_pct: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MemorySnapshot {
    total_ram_mb: u64,
    available_ram_mb: u64,
    swap_total_mb: u64,
    swap_available_mb: u64,
}

/// Classify a host into `light`, `standard`, or `heavy` based on CPU, RAM, and swap.
pub fn classify_tier(logical_cores: usize, total_ram_mb: u64, swap_total_mb: u64) -> ResourceTier {
    if logical_cores <= 4 || (total_ram_mb < 10_240 && swap_total_mb == 0) {
        ResourceTier::Light
    } else if logical_cores >= 12 && total_ram_mb >= 24_576 {
        ResourceTier::Heavy
    } else {
        ResourceTier::Standard
    }
}

/// Compute a conservative recommended parallel build job count (`-j`).
pub fn recommend_build_jobs(logical_cores: usize, total_ram_mb: u64, tier: ResourceTier) -> usize {
    let cores = logical_cores.max(1);
    let mem_cap = (total_ram_mb / 2048).max(1) as usize;
    let core_target = match tier {
        ResourceTier::Light => (cores / 2).clamp(1, 2),
        ResourceTier::Standard => cores.saturating_sub(2).max(2).min(cores),
        ResourceTier::Heavy => cores.saturating_sub(2).max(4).min(cores),
    };
    core_target.min(mem_cap).max(1)
}

/// Compute the default number of concurrent builds allowed on this host
/// based on logical CPU cores and total RAM, with no arbitrary upper cap.
pub fn recommend_default_slots(
    logical_cores: usize,
    total_ram_mb: u64,
    tier: ResourceTier,
) -> usize {
    if tier == ResourceTier::Light {
        return 1;
    }
    let core_slots = (logical_cores / 4).max(1);
    let ram_slots = ((total_ram_mb / 12_288) as usize).max(1);
    core_slots.min(ram_slots).max(1)
}

/// Convert a default slot count into a per-task weight within the 100-unit budget pool.
pub fn default_weight_for_slots(slots: usize) -> u32 {
    let s = slots.max(1) as u32;
    (100 / s).max(1)
}

/// Collect a complete cross-platform host resource profile.
pub fn probe_host(path: Option<&Path>) -> Result<HostProbe> {
    let logical_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let mem = query_memory()?;
    let (disk_path, disk_free_gb) = query_disk_free_gb(path)?;
    let tier = classify_tier(logical_cores, mem.total_ram_mb, mem.swap_total_mb);
    let recommended_build_jobs = recommend_build_jobs(logical_cores, mem.total_ram_mb, tier);
    let default_concurrent_slots = recommend_default_slots(logical_cores, mem.total_ram_mb, tier);
    let default_weight = default_weight_for_slots(default_concurrent_slots);

    Ok(HostProbe {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        logical_cores,
        total_ram_mb: mem.total_ram_mb,
        available_ram_mb: mem.available_ram_mb,
        swap_total_mb: mem.swap_total_mb,
        swap_available_mb: mem.swap_available_mb,
        disk_path,
        disk_free_gb,
        tier,
        recommended_build_jobs,
        default_concurrent_slots,
        default_weight,
    })
}

/// Query host physical memory, commit headroom, and OS pressure signals without
/// touching disk/filesystem stats.
pub fn query_host_memory() -> Result<HostMemorySnapshot> {
    #[cfg(target_os = "linux")]
    {
        let content =
            std::fs::read_to_string("/proc/meminfo").context("Failed to read /proc/meminfo")?;
        let mut snap = parse_proc_meminfo_host(&content)?;
        if let Ok(psi_content) = std::fs::read_to_string("/proc/pressure/memory") {
            let parsed = parse_linux_memory_psi(&psi_content);
            snap.psi_some_avg10 = parsed.some_avg10;
            snap.psi_full_avg10 = parsed.full_avg10;
            let (some_delta, full_delta) = sample_linux_psi_delta(parsed);
            snap.psi_some_delta_pct = some_delta;
            snap.psi_full_delta_pct = full_delta;
        }
        Ok(snap)
    }

    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;

        let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
        if ok == 0 {
            return Err(anyhow!(
                "GlobalMemoryStatusEx failed (Win32 error: {})",
                unsafe { GetLastError() }
            ));
        }

        let low_memory_notification = query_windows_low_memory_notification(status.ullAvailPhys);
        Ok(host_memory_from_windows_status(
            status.ullTotalPhys,
            status.ullAvailPhys,
            status.ullTotalPageFile,
            status.ullAvailPageFile,
            low_memory_notification,
        ))
    }

    #[cfg(all(not(target_os = "linux"), not(windows)))]
    {
        Ok(HostMemorySnapshot::default())
    }
}

/// Evaluate preflight thresholds against a probed host profile.
/// Returns a list of human-readable violation descriptions (empty when all checks pass).
pub fn evaluate_preflight(
    probe: &HostProbe,
    min_cores: Option<usize>,
    min_ram_mb: Option<u64>,
) -> Vec<String> {
    let mut violations = Vec::new();
    if let Some(req_cores) = min_cores
        && probe.logical_cores < req_cores
    {
        violations.push(format!(
            "logical cores {} < required {}",
            probe.logical_cores, req_cores
        ));
    }
    if let Some(req_ram) = min_ram_mb
        && probe.total_ram_mb < req_ram
    {
        violations.push(format!(
            "total RAM {} MB < required {} MB",
            probe.total_ram_mb, req_ram
        ));
    }
    violations
}

/// Format a concise human-readable summary of the host resource profile.
pub fn format_probe_summary(probe: &HostProbe, theme: &ColorTheme) -> String {
    let tier_label = match probe.tier {
        ResourceTier::Light => theme.bold_yellow("light"),
        ResourceTier::Standard => theme.bold_cyan("standard"),
        ResourceTier::Heavy => theme.bold_green("heavy"),
    };

    let swap_desc = if probe.swap_total_mb == 0 {
        "none (0 MB)".to_string()
    } else {
        format!(
            "{} MB total ({} MB available)",
            probe.swap_total_mb, probe.swap_available_mb
        )
    };

    format!(
        "{} Host Resource Profile ({}/{})\n\
         \x20 Tier:             {}\n\
         \x20 Logical Cores:    {}\n\
         \x20 Memory (RAM):     {} MB total ({} MB available)\n\
         \x20 Swap:             {}\n\
         \x20 Disk Free:        {:.2} GB ({})\n\
         \x20 Recommended Jobs: {}\n\
         \x20 Default Slots:    {} (weight {})",
        theme.badge_bque(),
        probe.os,
        probe.arch,
        tier_label,
        probe.logical_cores,
        probe.total_ram_mb,
        probe.available_ram_mb,
        swap_desc,
        probe.disk_free_gb,
        probe.disk_path,
        probe.recommended_build_jobs,
        probe.default_concurrent_slots,
        probe.default_weight,
    )
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_meminfo_kb(content: &str) -> Result<(u64, u64, u64, u64)> {
    let mut mem_total_kb: Option<u64> = None;
    let mut mem_available_kb: Option<u64> = None;
    let mut mem_free_kb: Option<u64> = None;
    let mut buffers_kb: Option<u64> = None;
    let mut cached_kb: Option<u64> = None;
    let mut swap_total_kb: Option<u64> = None;
    let mut swap_free_kb: Option<u64> = None;

    for line in content.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let value_kb = rest
            .split_whitespace()
            .next()
            .and_then(|v| v.parse::<u64>().ok());
        let Some(kb) = value_kb else {
            continue;
        };
        match key.trim() {
            "MemTotal" => mem_total_kb = Some(kb),
            "MemAvailable" => mem_available_kb = Some(kb),
            "MemFree" => mem_free_kb = Some(kb),
            "Buffers" => buffers_kb = Some(kb),
            "Cached" => cached_kb = Some(kb),
            "SwapTotal" => swap_total_kb = Some(kb),
            "SwapFree" => swap_free_kb = Some(kb),
            _ => {}
        }
    }

    let total_kb = mem_total_kb.ok_or_else(|| anyhow!("MemTotal not found in /proc/meminfo"))?;
    let available_kb = mem_available_kb.unwrap_or_else(|| {
        mem_free_kb
            .unwrap_or(0)
            .saturating_add(buffers_kb.unwrap_or(0))
            .saturating_add(cached_kb.unwrap_or(0))
    });
    let swap_total = swap_total_kb.unwrap_or(0);
    let swap_free = swap_free_kb.unwrap_or(0).min(swap_total);

    Ok((total_kb, available_kb, swap_total, swap_free))
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_meminfo(content: &str) -> Result<MemorySnapshot> {
    let (total_kb, available_kb, swap_total, swap_free) = parse_proc_meminfo_kb(content)?;

    Ok(MemorySnapshot {
        total_ram_mb: total_kb / 1024,
        available_ram_mb: available_kb / 1024,
        swap_total_mb: swap_total / 1024,
        swap_available_mb: swap_free / 1024,
    })
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_meminfo_host(content: &str) -> Result<HostMemorySnapshot> {
    let (total_kb, available_kb, swap_total_kb, swap_free_kb) = parse_proc_meminfo_kb(content)?;
    let total_phys_bytes = total_kb.saturating_mul(1024);
    let avail_phys_bytes = available_kb.saturating_mul(1024);
    let swap_total_bytes = swap_total_kb.saturating_mul(1024);
    let swap_free_bytes = swap_free_kb.saturating_mul(1024);

    Ok(HostMemorySnapshot {
        total_phys_bytes,
        avail_phys_bytes,
        total_commit_bytes: total_phys_bytes.saturating_add(swap_total_bytes),
        avail_commit_bytes: avail_phys_bytes.saturating_add(swap_free_bytes),
        low_memory_notification: false,
        psi_some_avg10: None,
        psi_full_avg10: None,
        psi_some_delta_pct: None,
        psi_full_delta_pct: None,
    })
}

#[cfg(any(target_os = "linux", test))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ParsedLinuxPsi {
    some_avg10: Option<f64>,
    full_avg10: Option<f64>,
    some_total_us: Option<u64>,
    full_total_us: Option<u64>,
}

#[cfg(any(target_os = "linux", test))]
#[derive(Clone, Copy, Debug)]
struct PsiSampleState {
    sampled_at: Instant,
    some_total_us: Option<u64>,
    full_total_us: Option<u64>,
}

#[cfg(target_os = "linux")]
fn sample_linux_psi_delta(parsed: ParsedLinuxPsi) -> (Option<f64>, Option<f64>) {
    use std::sync::Mutex;

    static PSI_SAMPLE_STATE: Mutex<Option<PsiSampleState>> = Mutex::new(None);
    let now = Instant::now();
    match PSI_SAMPLE_STATE.lock() {
        Ok(mut guard) => update_psi_delta(&mut guard, parsed, now),
        Err(poisoned) => update_psi_delta(&mut poisoned.into_inner(), parsed, now),
    }
}

#[cfg(any(target_os = "linux", test))]
fn compute_psi_delta_pct(
    prev_total_us: Option<u64>,
    curr_total_us: Option<u64>,
    elapsed: Duration,
) -> Option<f64> {
    let elapsed_us = elapsed.as_micros();
    if elapsed_us == 0 {
        return None;
    }
    let prev = prev_total_us?;
    let curr = curr_total_us?;
    let delta_us = curr.saturating_sub(prev);
    let pct = (delta_us as f64 / elapsed_us as f64) * 100.0;
    Some(pct.clamp(0.0, 100.0))
}

#[cfg(any(target_os = "linux", test))]
fn update_psi_delta(
    state: &mut Option<PsiSampleState>,
    parsed: ParsedLinuxPsi,
    now: Instant,
) -> (Option<f64>, Option<f64>) {
    let deltas = if let Some(prev) = *state {
        let elapsed = now.saturating_duration_since(prev.sampled_at);
        (
            compute_psi_delta_pct(prev.some_total_us, parsed.some_total_us, elapsed),
            compute_psi_delta_pct(prev.full_total_us, parsed.full_total_us, elapsed),
        )
    } else {
        (None, None)
    };
    *state = Some(PsiSampleState {
        sampled_at: now,
        some_total_us: parsed.some_total_us,
        full_total_us: parsed.full_total_us,
    });
    deltas
}

#[cfg(any(target_os = "linux", test))]
fn parse_linux_memory_psi(content: &str) -> ParsedLinuxPsi {
    let mut parsed = ParsedLinuxPsi::default();

    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(kind) = parts.next() else {
            continue;
        };
        let mut avg10 = None;
        let mut total_us = None;
        for token in parts {
            if let Some(val) = token.strip_prefix("avg10=") {
                avg10 = val.parse::<f64>().ok();
            } else if let Some(val) = token.strip_prefix("total=") {
                total_us = val.parse::<u64>().ok();
            }
        }
        match kind {
            "some" => {
                parsed.some_avg10 = avg10;
                parsed.some_total_us = total_us;
            }
            "full" => {
                parsed.full_avg10 = avg10;
                parsed.full_total_us = total_us;
            }
            _ => {}
        }
    }

    parsed
}

#[cfg(any(windows, test))]
fn memory_snapshot_from_windows_status(
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
) -> MemorySnapshot {
    // On Windows, `ullTotalPageFile` is the commit limit (RAM + pagefile) and
    // `ullAvailPageFile` is remaining commit headroom, NOT `avail_phys + avail_pagefile`.
    // Never subtract `ullAvailPhys` from `ullAvailPageFile`.
    let swap_total_bytes = total_page_file.saturating_sub(total_phys);
    let swap_avail_bytes = avail_page_file.min(swap_total_bytes);

    MemorySnapshot {
        total_ram_mb: total_phys / BYTES_PER_MB,
        available_ram_mb: avail_phys / BYTES_PER_MB,
        swap_total_mb: swap_total_bytes / BYTES_PER_MB,
        swap_available_mb: swap_avail_bytes / BYTES_PER_MB,
    }
}

#[cfg(any(windows, test))]
const WINDOWS_LOW_MEM_COOLDOWN: Duration = Duration::from_secs(5);
#[cfg(any(windows, test))]
const WINDOWS_LOW_MEM_RELEASE_AVAIL_PHYS_BYTES: u64 = 512 * BYTES_PER_MB;

/// Rising-edge latch with a 5s hysteresis cooldown for Windows
/// `LowMemoryResourceNotification`. Releases only when the kernel signal
/// clears, the cooldown has elapsed, and physical RAM exceeds 512 MiB.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Default)]
struct WindowsLowMemLatch {
    latched: bool,
    last_signaled_at: Option<Instant>,
}

#[cfg(any(windows, test))]
impl WindowsLowMemLatch {
    const fn new() -> Self {
        Self {
            latched: false,
            last_signaled_at: None,
        }
    }

    fn update(&mut self, kernel_low_mem: bool, avail_phys_bytes: u64, now: Instant) -> bool {
        if kernel_low_mem {
            self.latched = true;
            self.last_signaled_at = Some(now);
            return true;
        }
        if !self.latched {
            return false;
        }
        let cooldown_elapsed = self
            .last_signaled_at
            .is_some_and(|at| now.saturating_duration_since(at) >= WINDOWS_LOW_MEM_COOLDOWN);
        if cooldown_elapsed && avail_phys_bytes > WINDOWS_LOW_MEM_RELEASE_AVAIL_PHYS_BYTES {
            self.latched = false;
            self.last_signaled_at = None;
            false
        } else {
            true
        }
    }
}

#[cfg(any(windows, test))]
fn host_memory_from_windows_status(
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    low_memory_notification: bool,
) -> HostMemorySnapshot {
    HostMemorySnapshot {
        total_phys_bytes: total_phys,
        avail_phys_bytes: avail_phys,
        total_commit_bytes: total_page_file,
        avail_commit_bytes: avail_page_file,
        low_memory_notification,
        psi_some_avg10: None,
        psi_full_avg10: None,
        psi_some_delta_pct: None,
        psi_full_delta_pct: None,
    }
}

#[cfg(windows)]
struct LowMemoryNotificationHandle {
    handle: windows_sys::Win32::Foundation::HANDLE,
}

// SAFETY: Win32 memory resource notification handles are kernel objects safe to
// query concurrently via `QueryMemoryResourceNotification`.
#[cfg(windows)]
unsafe impl Send for LowMemoryNotificationHandle {}
#[cfg(windows)]
unsafe impl Sync for LowMemoryNotificationHandle {}

#[cfg(windows)]
impl LowMemoryNotificationHandle {
    fn create() -> Option<Self> {
        use windows_sys::Win32::System::Memory::{
            CreateMemoryResourceNotification, LowMemoryResourceNotification,
        };
        let handle = unsafe { CreateMemoryResourceNotification(LowMemoryResourceNotification) };
        if handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    fn is_low_memory(&self) -> bool {
        use windows_sys::Win32::Foundation::BOOL;
        use windows_sys::Win32::System::Memory::QueryMemoryResourceNotification;
        let mut low_memory: BOOL = 0;
        let ok = unsafe { QueryMemoryResourceNotification(self.handle, &mut low_memory) };
        ok != 0 && low_memory != 0
    }
}

#[cfg(windows)]
impl Drop for LowMemoryNotificationHandle {
    fn drop(&mut self) {
        use windows_sys::Win32::Foundation::CloseHandle;
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(windows)]
fn query_windows_low_memory_notification(avail_phys_bytes: u64) -> bool {
    use std::sync::{Mutex, OnceLock};

    static HANDLE: OnceLock<Option<LowMemoryNotificationHandle>> = OnceLock::new();
    static LATCH: Mutex<WindowsLowMemLatch> = Mutex::new(WindowsLowMemLatch::new());

    let kernel_low_mem = HANDLE
        .get_or_init(LowMemoryNotificationHandle::create)
        .as_ref()
        .is_some_and(LowMemoryNotificationHandle::is_low_memory);

    let now = Instant::now();
    match LATCH.lock() {
        Ok(mut latch) => latch.update(kernel_low_mem, avail_phys_bytes, now),
        Err(poisoned) => poisoned
            .into_inner()
            .update(kernel_low_mem, avail_phys_bytes, now),
    }
}

#[cfg(target_os = "linux")]
fn query_memory() -> Result<MemorySnapshot> {
    let content =
        std::fs::read_to_string("/proc/meminfo").context("Failed to read /proc/meminfo")?;
    parse_proc_meminfo(&content)
}

#[cfg(windows)]
fn query_memory() -> Result<MemorySnapshot> {
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;

    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return Err(anyhow!(
            "GlobalMemoryStatusEx failed (Win32 error: {})",
            unsafe { GetLastError() }
        ));
    }

    Ok(memory_snapshot_from_windows_status(
        status.ullTotalPhys,
        status.ullAvailPhys,
        status.ullTotalPageFile,
        status.ullAvailPageFile,
    ))
}

#[cfg(all(not(target_os = "linux"), not(windows)))]
fn query_memory() -> Result<MemorySnapshot> {
    Ok(MemorySnapshot {
        total_ram_mb: 0,
        available_ram_mb: 0,
        swap_total_mb: 0,
        swap_available_mb: 0,
    })
}

fn resolve_probe_dir(path: Option<&Path>) -> Result<(PathBuf, String)> {
    let raw = match path {
        Some(p) => p.to_path_buf(),
        None => std::env::current_dir().context("Failed to determine current working directory")?,
    };

    if !raw.exists() {
        return Err(anyhow!("Probe path does not exist: {}", raw.display()));
    }

    let canonical = std::fs::canonicalize(&raw).unwrap_or(raw);
    let query_dir = if canonical.is_file() {
        canonical
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| canonical.clone())
    } else {
        canonical
    };

    let display = strip_windows_verbatim_prefix(&query_dir.to_string_lossy());
    Ok((query_dir, display))
}

fn strip_windows_verbatim_prefix(path: &str) -> String {
    if let Some(stripped) = path.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        path.to_string()
    }
}

fn round_gb(bytes: u128) -> f64 {
    let gb = bytes as f64 / BYTES_PER_GB;
    (gb * 100.0).round() / 100.0
}

#[cfg(unix)]
fn query_disk_free_gb(path: Option<&Path>) -> Result<(String, f64)> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let (query_dir, display) = resolve_probe_dir(path)?;
    let c_path = CString::new(query_dir.as_os_str().as_bytes())
        .with_context(|| format!("Path contains interior NUL byte: {}", display))?;

    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let res = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if res != 0 {
        return Err(anyhow!(
            "statvfs failed for '{}': {}",
            display,
            std::io::Error::last_os_error()
        ));
    }

    #[allow(clippy::unnecessary_cast)]
    let block_size = if stat.f_frsize > 0 {
        stat.f_frsize as u128
    } else {
        stat.f_bsize as u128
    };
    #[allow(clippy::unnecessary_cast)]
    let free_bytes = (stat.f_bavail as u128).saturating_mul(block_size);

    Ok((display, round_gb(free_bytes)))
}

#[cfg(windows)]
fn query_disk_free_gb(path: Option<&Path>) -> Result<(String, f64)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let (query_dir, display) = resolve_probe_dir(path)?;
    let wide: Vec<u16> = query_dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut free_bytes_available: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_free_bytes: u64 = 0;

    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_bytes_available,
            &mut total_bytes,
            &mut total_free_bytes,
        )
    };
    if ok == 0 {
        return Err(anyhow!(
            "GetDiskFreeSpaceExW failed for '{}' (Win32 error: {})",
            display,
            unsafe { GetLastError() }
        ));
    }

    Ok((display, round_gb(u128::from(free_bytes_available))))
}

#[cfg(all(not(unix), not(windows)))]
fn query_disk_free_gb(path: Option<&Path>) -> Result<(String, f64)> {
    let (_, display) = resolve_probe_dir(path)?;
    Ok((display, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_tier_light_on_low_cores() {
        assert_eq!(classify_tier(2, 16_384, 4_096), ResourceTier::Light);
        assert_eq!(classify_tier(4, 32_768, 8_192), ResourceTier::Light);
    }

    #[test]
    fn test_classify_tier_light_on_low_ram_without_swap() {
        assert_eq!(classify_tier(8, 8_192, 0), ResourceTier::Light);
        assert_eq!(classify_tier(8, 10_239, 0), ResourceTier::Light);
        // With swap present and >4 cores, it moves up to standard.
        assert_eq!(classify_tier(8, 8_192, 2_048), ResourceTier::Standard);
    }

    #[test]
    fn test_classify_tier_standard_and_heavy() {
        assert_eq!(classify_tier(8, 16_384, 0), ResourceTier::Standard);
        assert_eq!(classify_tier(12, 16_384, 0), ResourceTier::Standard);
        assert_eq!(classify_tier(10, 32_768, 0), ResourceTier::Standard);
        assert_eq!(classify_tier(12, 24_576, 0), ResourceTier::Heavy);
        assert_eq!(classify_tier(24, 65_536, 8_192), ResourceTier::Heavy);
    }

    #[test]
    fn test_recommend_build_jobs() {
        assert_eq!(recommend_build_jobs(2, 4_096, ResourceTier::Light), 1);
        assert_eq!(recommend_build_jobs(4, 8_192, ResourceTier::Light), 2);
        assert_eq!(recommend_build_jobs(8, 16_384, ResourceTier::Standard), 6);
        // Low RAM caps jobs below core count.
        assert_eq!(recommend_build_jobs(8, 4_096, ResourceTier::Standard), 2);
        assert_eq!(recommend_build_jobs(16, 32_768, ResourceTier::Heavy), 14);
    }

    #[test]
    fn test_parse_proc_meminfo() {
        let sample = "\
MemTotal:       16384000 kB
MemFree:         2048000 kB
MemAvailable:    8192000 kB
Buffers:          512000 kB
Cached:          4096000 kB
SwapTotal:       4096000 kB
SwapFree:        3072000 kB
";
        let snap = parse_proc_meminfo(sample).expect("parse meminfo");
        assert_eq!(snap.total_ram_mb, 16000);
        assert_eq!(snap.available_ram_mb, 8000);
        assert_eq!(snap.swap_total_mb, 4000);
        assert_eq!(snap.swap_available_mb, 3000);

        let host = parse_proc_meminfo_host(sample).expect("parse host meminfo");
        assert_eq!(host.total_phys_bytes, 16_384_000 * 1024);
        assert_eq!(host.avail_phys_bytes, 8_192_000 * 1024);
        assert_eq!(host.total_commit_bytes, (16_384_000 + 4_096_000) * 1024);
        assert_eq!(host.avail_commit_bytes, (8_192_000 + 3_072_000) * 1024);
        assert!(!host.low_memory_notification);
    }

    #[test]
    fn test_parse_proc_meminfo_fallback_without_available() {
        let sample = "\
MemTotal:        8192000 kB
MemFree:         1024000 kB
Buffers:         1024000 kB
Cached:          2048000 kB
SwapTotal:             0 kB
SwapFree:              0 kB
";
        let snap = parse_proc_meminfo(sample).expect("parse meminfo");
        assert_eq!(snap.total_ram_mb, 8000);
        assert_eq!(snap.available_ram_mb, 4000);
        assert_eq!(snap.swap_total_mb, 0);
        assert_eq!(snap.swap_available_mb, 0);
    }

    #[test]
    fn test_parse_linux_memory_psi() {
        let sample = "\
some avg10=12.50 avg60=4.20 avg300=1.00 total=123456
full avg10=3.75 avg60=1.10 avg300=0.00 total=45678
";
        let parsed = parse_linux_memory_psi(sample);
        assert_eq!(parsed.some_avg10, Some(12.50));
        assert_eq!(parsed.full_avg10, Some(3.75));
        assert_eq!(parsed.some_total_us, Some(123_456));
        assert_eq!(parsed.full_total_us, Some(45_678));
        assert_eq!(parse_linux_memory_psi(""), ParsedLinuxPsi::default());
    }

    #[test]
    fn test_linux_psi_delta_computation() {
        let mut state: Option<PsiSampleState> = None;
        let t0 = Instant::now();
        let s0 = ParsedLinuxPsi {
            some_avg10: Some(0.0),
            full_avg10: Some(0.0),
            some_total_us: Some(1_000_000),
            full_total_us: Some(200_000),
        };
        // First sample has no previous state -> None deltas.
        assert_eq!(update_psi_delta(&mut state, s0, t0), (None, None));

        // 500ms later: +150ms some stall (30%), +80ms full stall (16%).
        let t1 = t0 + Duration::from_millis(500);
        let s1 = ParsedLinuxPsi {
            some_avg10: Some(1.0),
            full_avg10: Some(0.5),
            some_total_us: Some(1_150_000),
            full_total_us: Some(280_000),
        };
        let (some_d, full_d) = update_psi_delta(&mut state, s1, t1);
        assert!((some_d.expect("some delta") - 30.0).abs() < 1e-6);
        assert!((full_d.expect("full delta") - 16.0).abs() < 1e-6);

        // Same timestamp (zero elapsed) degrades safely to None.
        assert_eq!(update_psi_delta(&mut state, s1, t1), (None, None));
    }

    #[test]
    fn test_windows_low_memory_latch_hysteresis() {
        let mut latch = WindowsLowMemLatch::new();
        let t0 = Instant::now();
        let high_avail = 2048 * BYTES_PER_MB;
        let low_avail = 400 * BYTES_PER_MB;

        // Initially unlatched.
        assert!(!latch.update(false, high_avail, t0));

        // Rising edge immediately latches.
        assert!(latch.update(true, low_avail, t0));

        // Kernel signal clears at +2s, but cooldown (5s) has not elapsed -> stays latched.
        assert!(latch.update(false, high_avail, t0 + Duration::from_secs(2)));

        // At +5s, cooldown elapsed, but avail_phys <= 512 MiB -> stays latched.
        assert!(latch.update(false, 512 * BYTES_PER_MB, t0 + Duration::from_secs(5)));

        // At +5s with avail_phys > 512 MiB -> releases latch.
        assert!(!latch.update(false, 513 * BYTES_PER_MB, t0 + Duration::from_secs(5)));

        // Re-triggering latches again and resets cooldown timer.
        let t1 = t0 + Duration::from_secs(6);
        assert!(latch.update(true, high_avail, t1));
        assert!(latch.update(false, high_avail, t1 + Duration::from_secs(4)));
        assert!(!latch.update(false, high_avail, t1 + Duration::from_secs(5)));
    }

    #[test]
    fn test_windows_memory_status_does_not_subtract_avail_phys() {
        let gib = 1024 * BYTES_PER_MB;
        // 16 GiB RAM (10 GiB avail), 20 GiB commit limit (4 GiB pagefile), 8 GiB avail commit.
        // The old bug did `8 GiB - 10 GiB = 0` for swap_avail_bytes.
        let snap = memory_snapshot_from_windows_status(16 * gib, 10 * gib, 20 * gib, 8 * gib);
        assert_eq!(snap.total_ram_mb, 16 * 1024);
        assert_eq!(snap.available_ram_mb, 10 * 1024);
        assert_eq!(snap.swap_total_mb, 4 * 1024);
        assert_eq!(snap.swap_available_mb, 4 * 1024);

        let host = host_memory_from_windows_status(16 * gib, 10 * gib, 20 * gib, 8 * gib, true);
        assert_eq!(host.total_phys_bytes, 16 * gib);
        assert_eq!(host.avail_phys_bytes, 10 * gib);
        assert_eq!(host.total_commit_bytes, 20 * gib);
        assert_eq!(host.avail_commit_bytes, 8 * gib);
        assert!(host.low_memory_notification);
    }

    #[test]
    fn test_evaluate_preflight() {
        let probe = HostProbe {
            os: "linux".to_string(),
            arch: "x86_64".to_string(),
            logical_cores: 4,
            total_ram_mb: 8_192,
            available_ram_mb: 6_000,
            swap_total_mb: 0,
            swap_available_mb: 0,
            disk_path: "/tmp".to_string(),
            disk_free_gb: 25.5,
            tier: ResourceTier::Light,
            recommended_build_jobs: 2,
            default_concurrent_slots: 1,
            default_weight: 100,
        };

        assert!(evaluate_preflight(&probe, None, None).is_empty());
        assert!(evaluate_preflight(&probe, Some(4), Some(8_192)).is_empty());

        let violations = evaluate_preflight(&probe, Some(8), Some(16_384));
        assert_eq!(violations.len(), 2);
        assert!(violations[0].contains("logical cores 4 < required 8"));
        assert!(violations[1].contains("total RAM 8192 MB < required 16384 MB"));
    }

    #[test]
    fn test_strip_windows_verbatim_prefix() {
        assert_eq!(strip_windows_verbatim_prefix(r"\\?\C:\work"), r"C:\work");
        assert_eq!(strip_windows_verbatim_prefix("/tmp/repo"), "/tmp/repo");
    }

    #[test]
    fn test_probe_host_live() {
        let probe = probe_host(None).expect("live host probe");
        assert!(probe.logical_cores >= 1);
        assert!(probe.total_ram_mb > 0);
        assert!(probe.recommended_build_jobs >= 1);
        assert!(!probe.disk_path.is_empty());

        let mem = query_host_memory().expect("live host memory");
        assert!(mem.total_phys_bytes > 0);
    }

    #[test]
    fn test_recommend_default_slots_and_weights() {
        // Light tier stays serial
        assert_eq!(recommend_default_slots(4, 32_768, ResourceTier::Light), 1);
        assert_eq!(default_weight_for_slots(1), 100);

        // 8T / 32GB -> 2 slots (weight 50)
        assert_eq!(
            recommend_default_slots(8, 32_768, ResourceTier::Standard),
            2
        );
        assert_eq!(default_weight_for_slots(2), 50);

        // 20T / 16GB -> capped by 12 GiB/slot RAM budget to 1 slot (weight 100)
        assert_eq!(
            recommend_default_slots(20, 16_384, ResourceTier::Standard),
            1
        );

        // 20T / 24GB -> 2 slots (weight 50)
        assert_eq!(recommend_default_slots(20, 24_576, ResourceTier::Heavy), 2);

        // 20T / 32GB -> 2 slots (weight 50)
        assert_eq!(recommend_default_slots(20, 32_768, ResourceTier::Heavy), 2);
        assert_eq!(default_weight_for_slots(2), 50);

        // 64T / 128GB -> 10 slots (weight 10), no arbitrary upper cap
        assert_eq!(
            recommend_default_slots(64, 131_072, ResourceTier::Heavy),
            10
        );
        assert_eq!(default_weight_for_slots(10), 10);
    }
}
