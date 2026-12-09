use crate::cli::{
    CleanArgs, DEFAULT_STALL_TIMEOUT_SECS, LowResourcePolicy, MAX_MEMORY_ENV, MIN_FREE_MEMORY_ENV,
    PauseArgs, ProbeArgs, RunArgs, STALL_TIMEOUT_ENV, StatusArgs, parse_byte_size,
};
use crate::governor::{
    ActivityGovernorConfig, GovernorWorker, activity::sample_system_cpu_load,
    default_min_free_memory_bytes, evaluate_target_cpu_rate, has_parallel_memory_headroom,
};
use crate::job::{
    CpuTopology, JobObject, ProcessFreezer, apply_process_affinity, apply_process_priority,
};
use crate::lock::{NamedMutex, coord_mutex_name};
use crate::probe::{evaluate_preflight, format_probe_summary, probe_host, query_host_memory};
use crate::runner::{MonitorConfig, execute_child_command, execute_child_command_monitored};
use crate::state::process::ProcessIdentity;
use crate::state::{
    ActivityState, LockState, PauseState, StateStorage, TaskState, WaiterState, is_pid_alive,
    storage::WAITER_HEARTBEAT_INTERVAL,
};
use crate::ui::{ColorTheme, LiveProgressReporter, render_full_dashboard};
use anyhow::{Result, anyhow};
use chrono::Utc;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

const PREFLIGHT_DENIED_EXIT_CODE: i32 = 2;
const AUTO_PARALLEL_MAX_HOST_CPU: f64 = 0.70;

pub fn handle_probe(args: ProbeArgs) -> Result<()> {
    let profile = probe_host(args.path.as_deref())?;
    if args.json {
        let out = serde_json::to_string_pretty(&profile)?;
        println!("{}", out);
        return Ok(());
    }

    let theme = ColorTheme::new();
    println!("{}", format_probe_summary(&profile, &theme));
    Ok(())
}

pub fn handle_run(args: RunArgs) -> Result<i32> {
    if args.command.is_empty() {
        return Err(anyhow!("No command specified to run"));
    }

    let theme = ColorTheme::new();
    let stall_env = std::env::var(STALL_TIMEOUT_ENV).ok();
    let effective_stall_timeout = resolve_stall_timeout(
        args.stall_timeout,
        args.observer,
        stall_env.as_deref(),
        &theme,
    );
    let max_mem_env = std::env::var(MAX_MEMORY_ENV).ok();
    let effective_max_memory = resolve_max_memory(args.max_memory, max_mem_env.as_deref(), &theme);
    let min_free_env = std::env::var(MIN_FREE_MEMORY_ENV).ok();
    let total_phys_bytes = query_host_memory().map(|m| m.total_phys_bytes).unwrap_or(0);
    let effective_min_free_memory = resolve_min_free_memory(
        args.min_free_memory,
        args.observer,
        min_free_env.as_deref(),
        total_phys_bytes,
        &theme,
    );

    if args.min_cores.is_some() || args.min_ram_mb.is_some() {
        let profile = probe_host(args.cwd.as_deref())?;
        let violations = evaluate_preflight(&profile, args.min_cores, args.min_ram_mb);
        if !violations.is_empty() {
            let reason = violations.join("; ");
            match args.on_low_resource {
                LowResourcePolicy::Warn => {
                    eprintln!(
                        "{} {} Preflight resource check warning: {}",
                        theme.badge_bque(),
                        theme.bold_yellow("WARN"),
                        reason
                    );
                    eprintln!("{}", format_probe_summary(&profile, &theme));
                    eprintln!(
                        "{} Continuing execution because --on-low-resource=warn.",
                        theme.badge_bque()
                    );
                }
                LowResourcePolicy::Deny => {
                    eprintln!(
                        "{} {} Preflight resource check failed: {}",
                        theme.badge_bque(),
                        theme.bold_red("DENIED"),
                        reason
                    );
                    eprintln!("{}", format_probe_summary(&profile, &theme));
                    eprintln!(
                        "{} Refusing to start command because --on-low-resource=deny.",
                        theme.badge_bque()
                    );
                    return Ok(PREFLIGHT_DENIED_EXIT_CODE);
                }
            }
        }
    }

    let my_pid = std::process::id();
    let storage = StateStorage::new()?;
    let desc = args.desc.clone().unwrap_or_else(|| args.command.join(" "));
    let current_dir_str = crate::runner::display_cwd(args.cwd.as_deref());

    // Check reentrancy: if already running inside an active bque session, pass through directly
    let is_reentrant = std::env::var("BQUE_ACTIVE_PID")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .map(|pid| pid == my_pid || is_pid_alive(pid))
        .unwrap_or(false);

    if is_reentrant {
        return execute_child_command(&args.command, args.cwd.as_deref(), None);
    }

    // Calculate initial CPU rate (excluding active bque tasks so we don't self-throttle)
    let target_rate = if let Some(rate) = args.cpu_rate {
        rate
    } else {
        let config = ActivityGovernorConfig::default();
        let bque_cpu = storage.total_active_cpu_pct();
        crate::governor::activity::evaluate_target_cpu_rate_excluding(&config, bque_cpu)
    };

    let effective_weight = args
        .weight
        .unwrap_or_else(|| resolve_default_weight(args.cwd.as_deref()));
    let effective_scope = if args.no_scope {
        None
    } else if args.scope.is_some() {
        args.scope.clone()
    } else {
        resolve_auto_scope(args.cwd.as_deref())
    };

    if args.observer {
        let obs_state = LockState::record(
            my_pid,
            args.command.join(" "),
            desc.clone(),
            current_dir_str,
            format!("{:?}", args.priority),
            target_rate,
            true,
        );
        storage.register_observer(&obs_state)?;
    } else {
        let waiter = WaiterState::record(
            my_pid,
            args.command.join(" "),
            desc.clone(),
            current_dir_str.clone(),
            effective_weight,
            effective_scope.clone(),
        );
        storage.register_waiter(&waiter)?;
        let _waiter_guard = WaiterCleanupGuard {
            storage: storage.clone(),
            pid: my_pid,
        };

        let timeout = if args.timeout == 0 {
            Duration::ZERO
        } else {
            Duration::from_secs(args.timeout)
        };

        let coord_name = coord_mutex_name();
        let coord_mutex = NamedMutex::new(coord_name.clone());
        let mut reporter = LiveProgressReporter::new(my_pid, desc.clone());
        let start_wait = Instant::now();
        let mut last_heartbeat = Instant::now();

        loop {
            if timeout > Duration::ZERO && start_wait.elapsed() >= timeout {
                return Err(anyhow!(
                    "Timed out waiting for queue budget after {:?}",
                    timeout
                ));
            }

            let cpu_headroom_ok = if args.weight.is_none() {
                sample_system_cpu_load(Duration::from_millis(80))
                    .map(|load| load < AUTO_PARALLEL_MAX_HOST_CPU)
                    .unwrap_or(true)
            } else {
                true
            };
            let mem_headroom_ok = query_host_memory()
                .map(|host| has_parallel_memory_headroom(&host, effective_min_free_memory))
                .unwrap_or(true);

            let admitted = if let Ok(_coord) =
                coord_mutex.acquire_with_progress(Duration::from_millis(500), |_| Ok(()))
            {
                let _ = storage.reap();

                if last_heartbeat.elapsed() >= WAITER_HEARTBEAT_INTERVAL {
                    let _ = storage.touch_waiter(my_pid);
                    last_heartbeat = Instant::now();
                }

                let active_tasks = storage.list_active_tasks().unwrap_or_default();
                let has_any_active = !active_tasks.is_empty();
                let has_busy_active = active_tasks
                    .iter()
                    .any(|t| t.activity_state == ActivityState::Active);

                if (cpu_headroom_ok || !has_busy_active)
                    && (mem_headroom_ok || !has_any_active)
                    && storage.can_admit(my_pid, effective_weight, effective_scope.as_deref())?
                {
                    let mut task_state = TaskState::record(
                        my_pid,
                        args.command.join(" "),
                        desc.clone(),
                        current_dir_str.clone(),
                        format!("{:?}", args.priority),
                        target_rate,
                        effective_weight,
                        effective_scope.clone(),
                    );
                    task_state.stall_timeout_secs = effective_stall_timeout;
                    storage.register_task(&task_state)?;
                    let _ = storage.unregister_waiter(my_pid);
                    true
                } else {
                    false
                }
            } else {
                false
            };

            if admitted {
                reporter.finish_acquired(start_wait.elapsed().as_secs());
                break;
            }

            if let Ok(status) = storage.get_full_status() {
                reporter.tick_queue(&status, start_wait.elapsed().as_secs());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    // Remove the active task/observer record on every exit path, including errors and panics.
    let _record_guard = ActiveRecordGuard {
        storage: storage.clone(),
        pid: my_pid,
        observer: args.observer,
    };

    // Set process priority class (BelowNormal by default)
    if let Err(e) = apply_process_priority(args.priority) {
        eprintln!(
            "{} Warning: Failed to set priority {:?}: {}",
            theme.badge_bque(),
            args.priority,
            e
        );
    }

    // Set core affinity if requested
    if let Some(spec) = &args.cores {
        let topo = CpuTopology::query();
        match topo.parse_affinity_spec(spec) {
            Ok(mask) => {
                if let Err(e) = apply_process_affinity(mask) {
                    eprintln!(
                        "{} Warning: Failed to set core affinity: {}",
                        theme.badge_bque(),
                        e
                    );
                }
            }
            Err(e) => eprintln!(
                "{} Warning: Failed to parse affinity spec: {}",
                theme.badge_bque(),
                e
            ),
        }
    }

    // Initialize Job Object with CPU rate and optional memory limit
    let job_object = match JobObject::create(None) {
        Ok(job) => {
            let _ = job.set_cpu_rate(target_rate, args.hard_cap);
            if let Some(max_mem) = effective_max_memory {
                // Keep a modest kernel commit cushion above the watchdog cap so
                // gradual allocators are caught with full Memory Guard diagnostics
                // and exit 137 while sudden spikes remain kernel-bounded.
                let kernel_cap = max_mem.saturating_add((max_mem / 4).max(4 * 1024 * 1024));
                if let Err(e) = job.set_memory_limit(kernel_cap) {
                    eprintln!(
                        "{} Warning: Failed to set Job Object memory limit: {}",
                        theme.badge_bque(),
                        e
                    );
                }
            }
            Some(Arc::new(job))
        }
        Err(e) => {
            eprintln!(
                "{} Warning: Job Object creation failed: {}. Continuing without CPU rate throttle.",
                theme.badge_bque(),
                e
            );
            None
        }
    };

    // Start dynamic governor if enabled and no fixed rate specified
    let _governor = if !args.no_governor && args.cpu_rate.is_none() {
        job_object.as_ref().map(|job| {
            GovernorWorker::start(
                job.clone(),
                storage.clone(),
                my_pid,
                effective_weight,
                args.observer,
                target_rate,
                args.hard_cap,
            )
        })
    } else {
        None
    };

    // Pass environment variable for reentrant calls
    unsafe {
        std::env::set_var("BQUE_ACTIVE_PID", my_pid.to_string());
    }

    let monitor_cfg = MonitorConfig {
        storage: storage.clone(),
        pid: my_pid,
        observer: args.observer,
        yield_after_secs: if args.no_yield {
            None
        } else {
            Some(args.yield_after)
        },
        stall_timeout_secs: effective_stall_timeout,
        max_duration_secs: args.max_duration,
        max_memory_bytes: effective_max_memory,
        min_free_memory_bytes: effective_min_free_memory,
        disable_eco_qos: !matches!(args.priority, crate::cli::PriorityArg::Idle),
    };

    let exit_code = execute_child_command_monitored(
        &args.command,
        args.cwd.as_deref(),
        job_object,
        monitor_cfg,
    )?;

    crate::update::check_and_print_notice(&theme);

    Ok(exit_code)
}

/// Ensures a waiter file is removed if admission times out or errors.
struct WaiterCleanupGuard {
    storage: StateStorage,
    pid: u32,
}

impl Drop for WaiterCleanupGuard {
    fn drop(&mut self) {
        let _ = self.storage.unregister_waiter(self.pid);
    }
}

/// Removes the active task/observer record when the build ends, however it ends.
struct ActiveRecordGuard {
    storage: StateStorage,
    pid: u32,
    observer: bool,
}

impl Drop for ActiveRecordGuard {
    fn drop(&mut self) {
        let _ = if self.observer {
            self.storage.unregister_observer(self.pid)
        } else {
            self.storage.unregister_task(self.pid)
        };
    }
}

pub fn handle_status(args: StatusArgs) -> Result<()> {
    let storage = StateStorage::new()?;

    if args.json {
        let status = storage.get_full_status()?;
        let out = serde_json::to_string_pretty(&status)?;
        println!("{}", out);
        return Ok(());
    }

    let theme = ColorTheme::new();

    if args.watch {
        let mut last_count = 0;
        loop {
            let status = storage.get_full_status()?;
            let lines = render_full_dashboard(&status, None, None, &theme);
            let mut stdout = std::io::stdout().lock();
            if theme.enabled && last_count > 0 {
                let _ = write!(stdout, "\x1b[{}A\r", last_count);
            }
            for line in &lines {
                if theme.enabled {
                    let _ = writeln!(stdout, "\x1b[2K{}", line);
                } else {
                    let _ = writeln!(stdout, "{}", line);
                }
            }
            let _ = stdout.flush();
            last_count = lines.len();
            std::thread::sleep(Duration::from_secs(1));
        }
    } else {
        let status = storage.get_full_status()?;
        let lines = render_full_dashboard(&status, None, None, &theme);
        for line in lines {
            println!("{}", line);
        }
        crate::update::check_and_print_notice(&theme);
        Ok(())
    }
}

pub fn handle_pause(args: PauseArgs) -> Result<()> {
    let storage = StateStorage::new()?;
    let _ = storage.reap();
    let freezer = ProcessFreezer::new();

    let mut frozen_identities: Vec<ProcessIdentity> = Vec::new();
    for task in storage.list_active_tasks().unwrap_or_default() {
        if let Ok(ids) = freezer.suspend_process_tree_identities(task.pid) {
            frozen_identities.extend(ids);
        }
    }
    if !args.keep_observers {
        for obs in storage.list_observers().unwrap_or_default() {
            if let Ok(ids) = freezer.suspend_process_tree_identities(obs.pid) {
                frozen_identities.extend(ids);
            }
        }
    }

    let frozen_count = frozen_identities.len();
    let state = PauseState {
        paused_at: Utc::now(),
        reason: args.reason.clone(),
        paused_by_pid: std::process::id(),
        frozen_identities,
        keep_observers: args.keep_observers,
    };
    storage.save_pause_state(&state)?;
    let theme = ColorTheme::new();
    println!(
        "{} ⏸️  Background builds successfully paused.",
        theme.badge_bque()
    );
    println!("  Reason: {}", theme.bold_white(&args.reason));
    if frozen_count > 0 {
        println!(
            "  Frozen: {} active process(es)",
            theme.bold_cyan(&frozen_count.to_string())
        );
    }
    println!("  Run '{}' to unpause.", theme.cyan("bque resume"));
    Ok(())
}

pub fn handle_resume() -> Result<()> {
    let storage = StateStorage::new()?;
    let mut resumed_count = 0;
    if let Some(pause) = storage.load_pause_state()?
        && !pause.frozen_identities.is_empty()
    {
        let freezer = ProcessFreezer::new();
        resumed_count = freezer
            .resume_identities(&pause.frozen_identities)
            .unwrap_or(0);
    }
    storage.clear_pause_state()?;
    let theme = ColorTheme::new();
    if resumed_count > 0 {
        println!(
            "{} ▶️  Background builds resumed ({} process(es) unfrozen).",
            theme.badge_bque(),
            theme.bold_green(&resumed_count.to_string())
        );
    } else {
        println!("{} ▶️  Background builds resumed.", theme.badge_bque());
    }
    Ok(())
}

pub fn handle_clean(args: CleanArgs) -> Result<()> {
    let storage = StateStorage::new()?;
    let theme = ColorTheme::new();

    if args.force {
        let report = storage.force_clear()?;
        println!(
            "{} 🧹 Force-cleared queue state: {}.",
            theme.badge_bque(),
            theme.bold_cyan(&report.describe())
        );
        return Ok(());
    }

    let report = storage.reap()?;
    println!(
        "{} 🧹 Cleaned {} dead/orphaned state record(s): {}.",
        theme.badge_bque(),
        theme.bold_cyan(&report.total().to_string()),
        theme.dim(&report.describe())
    );
    Ok(())
}

#[allow(dead_code)]
fn _keep_evaluate_import() {
    let _ = evaluate_target_cpu_rate;
}

fn resolve_default_weight(cwd: Option<&Path>) -> u32 {
    probe_host(cwd).map(|p| p.default_weight).unwrap_or(100)
}

fn normalize_scope_path(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw = resolved.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    if cfg!(windows) {
        stripped.to_ascii_lowercase()
    } else {
        stripped.to_string()
    }
}

fn resolve_auto_scope_with_target_dir(
    cwd: Option<&Path>,
    cargo_target_dir: Option<&str>,
) -> Option<String> {
    let base_dir: PathBuf = match cwd {
        Some(p) => p.to_path_buf(),
        None => std::env::current_dir().ok()?,
    };

    if let Some(target_dir) = cargo_target_dir.map(str::trim).filter(|s| !s.is_empty()) {
        let p = Path::new(target_dir);
        let full = if p.is_absolute() {
            p.to_path_buf()
        } else {
            base_dir.join(p)
        };
        return Some(format!("target:{}", normalize_scope_path(&full)));
    }

    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(&base_dir)
        .args(["rev-parse", "--git-common-dir"])
        .output()
        && out.status.success()
    {
        let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !raw.is_empty() {
            let p = Path::new(&raw);
            let full = if p.is_absolute() {
                p.to_path_buf()
            } else {
                base_dir.join(p)
            };
            return Some(format!("git:{}", normalize_scope_path(&full)));
        }
    }

    Some(format!("cwd:{}", normalize_scope_path(&base_dir)))
}

fn resolve_auto_scope(cwd: Option<&Path>) -> Option<String> {
    let target_dir = std::env::var("CARGO_TARGET_DIR").ok();
    resolve_auto_scope_with_target_dir(cwd, target_dir.as_deref())
}

/// Resolve the effective stall timeout in seconds.
///
/// Precedence for non-observer tasks: CLI `--stall-timeout` > `BQUE_STALL_TIMEOUT` > `300s`.
/// A value of `0` disables the stall watchdog (`None`). Observer tasks always return `None`.
pub fn resolve_stall_timeout(
    cli_value: Option<u64>,
    observer: bool,
    env_override: Option<&str>,
    theme: &ColorTheme,
) -> Option<u64> {
    if observer {
        if cli_value.is_some() {
            eprintln!(
                "{} Warning: --stall-timeout is ignored in --observer mode.",
                theme.badge_bque()
            );
        }
        return None;
    }

    if let Some(val) = cli_value {
        return if val == 0 { None } else { Some(val) };
    }

    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            match trimmed.parse::<u64>() {
                Ok(0) => return None,
                Ok(val) => return Some(val),
                Err(_) => {
                    eprintln!(
                        "{} Warning: Invalid {}='{}'; falling back to default {}s.",
                        theme.badge_bque(),
                        STALL_TIMEOUT_ENV,
                        raw,
                        DEFAULT_STALL_TIMEOUT_SECS
                    );
                }
            }
        }
    }

    Some(DEFAULT_STALL_TIMEOUT_SECS)
}

/// Resolve the optional per-task memory cap in bytes.
///
/// Precedence: CLI `--max-memory` > `BQUE_MAX_MEMORY` > `None`.
/// A value of `0` disables the cap (`None`). Applies to both normal and `--observer` tasks.
pub fn resolve_max_memory(
    cli_value: Option<u64>,
    env_override: Option<&str>,
    theme: &ColorTheme,
) -> Option<u64> {
    if let Some(val) = cli_value {
        return if val == 0 { None } else { Some(val) };
    }

    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            match parse_byte_size(trimmed) {
                Ok(0) => return None,
                Ok(val) => return Some(val),
                Err(_) => {
                    eprintln!(
                        "{} Warning: Invalid {}='{}'; ignoring per-task memory cap.",
                        theme.badge_bque(),
                        MAX_MEMORY_ENV,
                        raw
                    );
                }
            }
        }
    }

    None
}

/// Resolve the host available RAM floor for the dynamic memory-pressure watchdog.
///
/// Precedence for non-observer tasks: CLI `--min-free-memory`, then `BQUE_MIN_FREE_MEMORY`,
/// then the fixed 512 MiB baseline floor. A value of `0` disables the watchdog (`None`).
/// Observer tasks are exempt by default and return `None`.
pub fn resolve_min_free_memory(
    cli_value: Option<u64>,
    observer: bool,
    env_override: Option<&str>,
    total_phys_bytes: u64,
    theme: &ColorTheme,
) -> Option<u64> {
    if observer {
        if cli_value.is_some() {
            eprintln!(
                "{} Warning: --min-free-memory is ignored in --observer mode.",
                theme.badge_bque()
            );
        }
        return None;
    }

    if let Some(val) = cli_value {
        return if val == 0 { None } else { Some(val) };
    }

    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            match parse_byte_size(trimmed) {
                Ok(0) => return None,
                Ok(val) => return Some(val),
                Err(_) => {
                    eprintln!(
                        "{} Warning: Invalid {}='{}'; falling back to default host memory floor.",
                        theme.badge_bque(),
                        MIN_FREE_MEMORY_ENV,
                        raw
                    );
                }
            }
        }
    }

    default_min_free_memory_bytes(total_phys_bytes)
}

#[cfg(test)]
mod stall_timeout_tests {
    use super::*;

    #[test]
    fn resolves_default_zero_env_and_observer() {
        let theme = ColorTheme::new();
        assert_eq!(resolve_stall_timeout(None, false, None, &theme), Some(300));
        assert_eq!(resolve_stall_timeout(Some(0), false, None, &theme), None);
        assert_eq!(
            resolve_stall_timeout(Some(45), false, Some("99"), &theme),
            Some(45)
        );
        assert_eq!(
            resolve_stall_timeout(None, false, Some("120"), &theme),
            Some(120)
        );
        assert_eq!(resolve_stall_timeout(None, false, Some("0"), &theme), None);
        assert_eq!(
            resolve_stall_timeout(None, false, Some("bad"), &theme),
            Some(300)
        );
        assert_eq!(resolve_stall_timeout(None, true, Some("60"), &theme), None);
        assert_eq!(resolve_stall_timeout(Some(60), true, None, &theme), None);
    }

    #[test]
    fn auto_scope_prefers_cargo_target_dir_and_falls_back() {
        let tmp = std::env::temp_dir();
        let scope = resolve_auto_scope_with_target_dir(Some(&tmp), Some("shared_target"))
            .expect("target scope");
        assert!(scope.starts_with("target:"), "got {scope}");

        let fallback = resolve_auto_scope_with_target_dir(Some(&tmp), None).expect("fallback");
        assert!(
            fallback.starts_with("cwd:") || fallback.starts_with("git:"),
            "got {fallback}"
        );
    }

    #[test]
    fn resolves_memory_guard_flags_env_and_observer() {
        let theme = ColorTheme::new();
        let gib = 1024 * 1024 * 1024;
        let mib = 1024 * 1024;

        // Per-task --max-memory
        assert_eq!(resolve_max_memory(None, None, &theme), None);
        assert_eq!(resolve_max_memory(Some(0), Some("512M"), &theme), None);
        assert_eq!(
            resolve_max_memory(Some(256 * mib), Some("512M"), &theme),
            Some(256 * mib)
        );
        assert_eq!(
            resolve_max_memory(None, Some("512M"), &theme),
            Some(512 * mib)
        );
        assert_eq!(resolve_max_memory(None, Some("0"), &theme), None);
        assert_eq!(resolve_max_memory(None, Some("invalid"), &theme), None);

        // Dynamic --min-free-memory (fixed 512 MiB baseline regardless of total RAM)
        assert_eq!(
            resolve_min_free_memory(None, false, None, 16 * gib, &theme),
            Some(512 * mib)
        );
        assert_eq!(
            resolve_min_free_memory(None, false, None, 8 * gib, &theme),
            Some(512 * mib)
        );
        assert_eq!(
            resolve_min_free_memory(Some(0), false, Some("2G"), 16 * gib, &theme),
            None
        );
        assert_eq!(
            resolve_min_free_memory(None, false, Some("2G"), 16 * gib, &theme),
            Some(2 * gib)
        );
        assert_eq!(
            resolve_min_free_memory(None, true, Some("2G"), 16 * gib, &theme),
            None
        );
        assert_eq!(
            resolve_min_free_memory(Some(2 * gib), true, None, 16 * gib, &theme),
            None
        );
    }
}
