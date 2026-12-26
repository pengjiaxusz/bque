use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcessIdentity {
    pub pid: u32,
    pub created_at_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Liveness {
    Alive,
    Dead,
    Reused,
    Inaccessible,
}

impl Liveness {
    pub fn is_stale(self) -> bool {
        matches!(self, Liveness::Dead | Liveness::Reused)
    }
}

impl ProcessIdentity {
    pub fn capture(pid: u32) -> Option<Self> {
        match probe(pid) {
            Probe::Born(created_at_ms) => Some(Self { pid, created_at_ms }),
            Probe::Gone | Probe::Inaccessible => None,
        }
    }

    pub fn classify(&self) -> Liveness {
        classify(Some(*self), self.pid, None)
    }

    pub fn started_at(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.created_at_ms)
    }
}

pub fn classify(
    identity: Option<ProcessIdentity>,
    pid: u32,
    recorded_at: Option<SystemTime>,
) -> Liveness {
    match probe(pid) {
        Probe::Gone => Liveness::Dead,
        Probe::Inaccessible => Liveness::Inaccessible,
        Probe::Born(created_at_ms) => {
            if let Some(identity) = identity {
                return if identity.created_at_ms == created_at_ms {
                    Liveness::Alive
                } else {
                    Liveness::Reused
                };
            }
            if let Some(recorded_at) = recorded_at
                && created_at_ms > epoch_millis(recorded_at).saturating_add(PID_REUSE_GRACE_MS)
            {
                return Liveness::Reused;
            }
            Liveness::Alive
        }
    }
}

const PID_REUSE_GRACE_MS: u64 = 5_000;

pub fn epoch_millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn system_time_from_unix_secs(secs: i64) -> SystemTime {
    if secs >= 0 {
        UNIX_EPOCH + Duration::from_secs(secs as u64)
    } else {
        UNIX_EPOCH - Duration::from_millis((-secs as u64) * 1_000)
    }
}

enum Probe {
    Born(u64),
    Gone,
    Inaccessible,
}

#[cfg(windows)]
fn probe(pid: u32) -> Probe {
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, FILETIME, GetLastError,
    };
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return if GetLastError() == ERROR_ACCESS_DENIED {
                Probe::Inaccessible
            } else {
                Probe::Gone
            };
        }

        let mut created: FILETIME = std::mem::zeroed();
        let mut exited: FILETIME = std::mem::zeroed();
        let mut kernel: FILETIME = std::mem::zeroed();
        let mut user: FILETIME = std::mem::zeroed();
        let ok = GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user);
        CloseHandle(handle);

        if ok == 0 {
            return Probe::Inaccessible;
        }
        Probe::Born(filetime_to_epoch_millis(created))
    }
}

#[cfg(windows)]
fn filetime_to_epoch_millis(ft: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    let ticks = ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64;
    (ticks / 10_000).saturating_sub(FILETIME_UNIX_EPOCH_OFFSET_MS)
}

#[cfg(windows)]
const FILETIME_UNIX_EPOCH_OFFSET_MS: u64 = 11_644_473_600_000;

#[cfg(target_os = "linux")]
fn probe(pid: u32) -> Probe {
    use std::io::ErrorKind;

    if pid == 0 || pid > i32::MAX as u32 {
        return Probe::Gone;
    }

    let stat_path = format!("/proc/{}/stat", pid);
    let content = match std::fs::read_to_string(&stat_path) {
        Ok(c) => c,
        Err(e) if e.kind() == ErrorKind::NotFound => return Probe::Gone,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
            return probe_kill_fallback(pid);
        }
        Err(_) => return probe_kill_fallback(pid),
    };

    let Some(close_paren) = content.rfind(')') else {
        return Probe::Inaccessible;
    };
    let rest = content[close_paren + 1..].trim_start();
    let mut fields = rest.split_whitespace();

    let Some(state) = fields.next() else {
        return Probe::Inaccessible;
    };
    if matches!(state, "Z" | "X" | "x") {
        return Probe::Gone;
    }

    let Some(starttime_str) = fields.nth(18) else {
        return Probe::Inaccessible;
    };
    let Ok(starttime_ticks) = starttime_str.parse::<u64>() else {
        return Probe::Inaccessible;
    };

    let Some(btime_secs) = boot_time_secs() else {
        return Probe::Inaccessible;
    };
    let ticks_per_sec = clock_ticks_per_sec();
    let offset_ms = starttime_ticks.saturating_mul(1_000) / ticks_per_sec;
    let created_at_ms = btime_secs.saturating_mul(1_000).saturating_add(offset_ms);
    Probe::Born(created_at_ms)
}

#[cfg(target_os = "linux")]
fn probe_kill_fallback(pid: u32) -> Probe {
    let res = unsafe { libc::kill(pid as libc::pid_t, 0) };
    if res == 0 {
        return Probe::Inaccessible;
    }
    match std::io::Error::last_os_error().raw_os_error() {
        Some(libc::EPERM) => Probe::Inaccessible,
        _ => Probe::Gone,
    }
}

#[cfg(target_os = "linux")]
fn boot_time_secs() -> Option<u64> {
    use std::sync::OnceLock;
    static BTIME: OnceLock<Option<u64>> = OnceLock::new();
    *BTIME.get_or_init(|| {
        let stat = std::fs::read_to_string("/proc/stat").ok()?;
        for line in stat.lines() {
            if let Some(rest) = line.strip_prefix("btime ") {
                return rest.trim().parse::<u64>().ok();
            }
        }
        None
    })
}

#[cfg(target_os = "linux")]
fn clock_ticks_per_sec() -> u64 {
    use std::sync::OnceLock;
    static CLK_TCK: OnceLock<u64> = OnceLock::new();
    *CLK_TCK.get_or_init(|| {
        let val = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        if val > 0 { val as u64 } else { 100 }
    })
}

#[cfg(all(not(windows), not(target_os = "linux")))]
fn probe(pid: u32) -> Probe {
    let _ = pid;
    Probe::Inaccessible
}
