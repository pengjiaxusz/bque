use crate::cli::format_bytes;
use crate::governor::{
    MEMORY_GUARD_EXIT_CODE, MemoryGuardConfig, MemoryGuardDecision, MemoryGuardEvaluator,
    TaskMemoryPeer,
};
use crate::job::{JobObject, cpu_delta_to_host_pct};
use crate::probe::{HostMemorySnapshot, query_host_memory};
use crate::state::{ActivityState, StateStorage};
use anyhow::{Context, Result, anyhow};
use chrono::Utc;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

#[cfg(unix)]
use std::sync::Once;

/// Exit code returned when `--stall-timeout` or `--max-duration` terminates a task.
pub const WATCHDOG_EXIT_CODE: i32 = 124;

#[cfg(windows)]
const WIN32_STATUS_NO_MEMORY: i32 = -1073741801; // 0xC0000017
#[cfg(windows)]
const WIN32_STATUS_COMMITMENT_LIMIT: i32 = -1073741523; // 0xC000012D

/// Host-normalized CPU percentage below which a task is considered low-activity
/// for Yielding purposes.
const YIELD_CPU_THRESHOLD_PCT: f64 = 5.0;
/// Host-normalized CPU percentage below which a task is considered stalled for
/// `--stall-timeout` purposes.
const STALL_CPU_THRESHOLD_PCT: f64 = 0.5;
/// Sampling cadence for the background activity & watchdog thread.
const SAMPLE_INTERVAL: Duration = Duration::from_secs(2);

#[cfg(unix)]
static ACTIVE_CHILD_PGID: AtomicI32 = AtomicI32::new(0);
#[cfg(unix)]
static SIGNAL_HANDLER_INIT: Once = Once::new();

#[cfg(unix)]
fn install_signal_forwarder() {
    SIGNAL_HANDLER_INIT.call_once(|| {
        let _ = ctrlc::set_handler(|| {
            let pgid = ACTIVE_CHILD_PGID.load(Ordering::SeqCst);
            if pgid > 0 {
                unsafe {
                    libc::kill(-pgid, libc::SIGTERM);
                }
            }
        });
    });
}

/// Configuration for the execution-phase activity monitor and watchdog.
pub struct MonitorConfig {
    pub storage: StateStorage,
    pub pid: u32,
    pub observer: bool,
    pub yield_after_secs: Option<u64>,
    pub stall_timeout_secs: Option<u64>,
    pub max_duration_secs: Option<u64>,
    pub max_memory_bytes: Option<u64>,
    pub min_free_memory_bytes: Option<u64>,
    pub disable_eco_qos: bool,
}

#[cfg(windows)]
fn resolve_program(program: &str) -> std::path::PathBuf {
    let path = Path::new(program);
    if program.contains('/') || program.contains('\\') {
        if path.is_file() {
            return path.to_path_buf();
        }
        if path.extension().is_none()
            && let Ok(pathext) = std::env::var("PATHEXT")
        {
            for ext in pathext.split(';').filter(|s| !s.is_empty()) {
                let ext_clean = ext.trim_start_matches('.');
                let candidate = path.with_extension(ext_clean);
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
        return path.to_path_buf();
    }

    if path.extension().is_some() && path.is_file() {
        return path.to_path_buf();
    }

    let default_exts = [".COM", ".EXE", ".BAT", ".CMD"];
    let pathext_var = std::env::var("PATHEXT").ok();
    let exts: Vec<&str> = match &pathext_var {
        Some(val) => val.split(';').filter(|s| !s.is_empty()).collect(),
        None => default_exts.to_vec(),
    };

    if let Ok(paths) = std::env::var("PATH") {
        for dir in std::env::split_paths(&paths) {
            if path.extension().is_none() {
                for ext in &exts {
                    let ext_clean = ext.trim_start_matches('.');
                    let candidate = dir.join(format!("{}.{}", program, ext_clean));
                    if candidate.is_file() {
                        return candidate;
                    }
                }
            }
            let direct = dir.join(program);
            if direct.is_file() {
                return direct;
            }
        }
    }

    path.to_path_buf()
}

#[cfg(not(windows))]
fn resolve_program(program: &str) -> std::path::PathBuf {
    Path::new(program).to_path_buf()
}

/// Absolute working directory recorded in the queue for display.
pub fn display_cwd(cwd: Option<&Path>) -> String {
    let absolute = match cwd {
        Some(path) if path.is_absolute() => path.to_path_buf(),
        Some(path) => std::env::current_dir()
            .map(|base| base.join(path))
            .unwrap_or_else(|_| path.to_path_buf()),
        None => std::env::current_dir().unwrap_or_default(),
    };
    absolute.to_string_lossy().to_string()
}

pub fn execute_child_command(
    command_args: &[String],
    cwd: Option<&Path>,
    job_object: Option<&JobObject>,
) -> Result<i32> {
    execute_child_command_internal(command_args, cwd, job_object, None, None)
}

pub fn execute_child_command_monitored(
    command_args: &[String],
    cwd: Option<&Path>,
    job_object: Option<Arc<JobObject>>,
    monitor: MonitorConfig,
) -> Result<i32> {
    let job_ref = job_object.as_deref();
    execute_child_command_internal(
        command_args,
        cwd,
        job_ref,
        job_object.clone(),
        Some(monitor),
    )
}

fn execute_child_command_internal(
    command_args: &[String],
    cwd: Option<&Path>,
    job_object: Option<&JobObject>,
    job_arc: Option<Arc<JobObject>>,
    monitor: Option<MonitorConfig>,
) -> Result<i32> {
    if command_args.is_empty() {
        return Err(anyhow!("Command argument list is empty"));
    }

    let program = &command_args[0];
    let args = &command_args[1..];
    #[cfg(windows)]
    let configured_max_memory = monitor.as_ref().and_then(|m| m.max_memory_bytes);

    let resolved_program = resolve_program(program);
    let mut cmd = Command::new(&resolved_program);
    cmd.args(args);

    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }

    cmd.stdin(Stdio::inherit());
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;

        install_signal_forwarder();
        // Place the child in its own process group so signals, CPU/memory accounting,
        // and cleanup reach every descendant compiler process.
        unsafe {
            cmd.pre_exec(|| {
                if libc::setpgid(0, 0) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }

    let mut child = cmd
        .spawn()
        .with_context(|| format!("Failed to start child process '{}'", program))?;

    #[cfg(unix)]
    let child_pgid = child.id() as i32;

    #[cfg(unix)]
    ACTIVE_CHILD_PGID.store(child_pgid, Ordering::SeqCst);

    if let Some(job) = job_object {
        #[cfg(windows)]
        {
            let handle = child.as_raw_handle() as isize;
            if let Err(e) = job.assign_process(handle) {
                eprintln!(
                    "[bque] Warning: Failed to assign child process to Job Object: {}",
                    e
                );
            } else if monitor.as_ref().is_some_and(|m| m.disable_eco_qos) {
                job.disable_eco_qos_for_all_processes();
            }
        }
        #[cfg(unix)]
        {
            let _ = job.assign_process(child_pgid as isize);
        }
    }

    let stop_monitor = Arc::new(AtomicBool::new(false));
    let termination_exit_code = Arc::new(AtomicI32::new(0));

    let monitor_handle = if let (Some(cfg), Some(job)) = (monitor, job_arc) {
        let stop = Arc::clone(&stop_monitor);
        let term_code = Arc::clone(&termination_exit_code);
        Some(std::thread::spawn(move || {
            run_activity_monitor(cfg, job, stop, term_code);
        }))
    } else {
        None
    };

    let status = child
        .wait()
        .with_context(|| format!("Error while waiting for child process '{}'", program))?;

    stop_monitor.store(true, Ordering::SeqCst);
    if let Some(handle) = monitor_handle {
        let _ = handle.join();
    }

    #[cfg(unix)]
    {
        ACTIVE_CHILD_PGID.store(0, Ordering::SeqCst);
        if let Some(job) = job_object {
            job.clear_process();
        }
    }

    let forced_code = termination_exit_code.load(Ordering::SeqCst);
    if forced_code != 0 {
        return Ok(forced_code);
    }

    #[cfg(unix)]
    let exit_code = {
        use std::os::unix::process::ExitStatusExt;
        status
            .code()
            .or_else(|| status.signal().map(|sig| 128 + sig))
            .unwrap_or(-1)
    };

    #[cfg(not(unix))]
    let exit_code = status.code().unwrap_or(-1);

    #[cfg(windows)]
    if let Some(cap_bytes) = configured_max_memory
        && (exit_code == WIN32_STATUS_NO_MEMORY || exit_code == WIN32_STATUS_COMMITMENT_LIMIT)
    {
        let host_avail = query_host_memory().map(|h| h.avail_phys_bytes).unwrap_or(0);
        eprintln!(
            "[bque] Memory Guard: per-task memory cap ({}) hit via Windows Job Object commit limit (host available {}); exiting {}.",
            format_bytes(cap_bytes),
            format_bytes(host_avail),
            MEMORY_GUARD_EXIT_CODE
        );
        return Ok(MEMORY_GUARD_EXIT_CODE);
    }

    Ok(exit_code)
}

fn run_activity_monitor(
    cfg: MonitorConfig,
    job: Arc<JobObject>,
    stop: Arc<AtomicBool>,
    termination_exit_code: Arc<AtomicI32>,
) {
    let logical_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1);
    let started_at = Instant::now();
    let task_start_secs = Utc::now().timestamp();
    let mut last_sample_at = Instant::now();
    let mut last_cpu_ms = job.total_cpu_time_ms().unwrap_or(0);
    let mut low_cpu_ms: u64 = 0;
    let mut stall_cpu_ms: u64 = 0;
    let mut activity_state = ActivityState::Active;
    let mut memory_guard = MemoryGuardEvaluator::new(MemoryGuardConfig::new(
        cfg.max_memory_bytes,
        cfg.min_free_memory_bytes,
        cfg.observer,
    ));
    let memory_guard_active =
        cfg.max_memory_bytes.is_some() || (!cfg.observer && cfg.min_free_memory_bytes.is_some());

    while !stop.load(Ordering::Relaxed) {
        if cfg.disable_eco_qos {
            job.disable_eco_qos_for_all_processes();
        }
        // Sleep in 250ms slices so shutdown is responsive when the child exits.
        let mut slept = Duration::ZERO;
        while slept < SAMPLE_INTERVAL {
            let step = Duration::from_millis(250).min(SAMPLE_INTERVAL - slept);
            std::thread::sleep(step);
            slept += step;
            if stop.load(Ordering::Relaxed) {
                return;
            }
            if let Some(max_secs) = cfg.max_duration_secs
                && started_at.elapsed() >= Duration::from_secs(max_secs)
            {
                eprintln!(
                    "[bque] Watchdog: max duration ({}s) exceeded; terminating child process tree (exit {}).",
                    max_secs, WATCHDOG_EXIT_CODE
                );
                termination_exit_code.store(WATCHDOG_EXIT_CODE, Ordering::SeqCst);
                let _ = job.terminate(WATCHDOG_EXIT_CODE as u32);
                return;
            }
        }

        let now = Instant::now();
        let elapsed_ms = now.duration_since(last_sample_at).as_millis() as u64;
        last_sample_at = now;

        let current_cpu_ms = job.total_cpu_time_ms().unwrap_or(last_cpu_ms);
        let delta_cpu_ms = current_cpu_ms.saturating_sub(last_cpu_ms);
        last_cpu_ms = current_cpu_ms;

        let cpu_pct = cpu_delta_to_host_pct(delta_cpu_ms, elapsed_ms, logical_cores);
        let task_memory_bytes = job.memory_usage_bytes();
        let is_frozen = cfg.storage.is_host_frozen();

        if !is_frozen {
            if cpu_pct < YIELD_CPU_THRESHOLD_PCT {
                low_cpu_ms = low_cpu_ms.saturating_add(elapsed_ms);
            } else {
                low_cpu_ms = 0;
            }

            if cpu_pct < STALL_CPU_THRESHOLD_PCT {
                stall_cpu_ms = stall_cpu_ms.saturating_add(elapsed_ms);
            } else {
                stall_cpu_ms = 0;
            }
        }

        let low_cpu_secs = low_cpu_ms / 1_000;
        let stall_secs = stall_cpu_ms / 1_000;

        if !cfg.observer {
            if !is_frozen && let Some(yield_after) = cfg.yield_after_secs {
                if low_cpu_secs >= yield_after {
                    activity_state = ActivityState::Yielding;
                } else if cpu_pct >= YIELD_CPU_THRESHOLD_PCT {
                    activity_state = ActivityState::Active;
                }
            }
            let _ = cfg.storage.update_task_activity(
                cfg.pid,
                cpu_pct,
                task_memory_bytes,
                low_cpu_secs,
                stall_secs,
                activity_state,
                None,
            );
        } else {
            let _ = cfg.storage.touch_observer(cfg.pid);
        }

        if !is_frozen && memory_guard_active {
            let host_mem = query_host_memory().unwrap_or_else(|_| HostMemorySnapshot::default());
            let peers: Vec<TaskMemoryPeer> = if !cfg.observer && cfg.min_free_memory_bytes.is_some()
            {
                cfg.storage
                    .list_active_tasks()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|t| TaskMemoryPeer {
                        pid: t.pid,
                        memory_bytes: t.memory_bytes,
                        start_time_secs: t.start_time.timestamp(),
                    })
                    .collect()
            } else {
                Vec::new()
            };

            match memory_guard.evaluate(
                cfg.pid,
                task_memory_bytes,
                task_start_secs,
                &host_mem,
                &peers,
            ) {
                MemoryGuardDecision::Allow => {}
                MemoryGuardDecision::TerminatePerTaskCap {
                    task_memory_bytes: used,
                    cap_bytes,
                } => {
                    eprintln!(
                        "[bque] Memory Guard: per-task memory cap exceeded (process tree {}, cap {}, host available {}); terminating child process tree (exit {}).",
                        format_bytes(used),
                        format_bytes(cap_bytes),
                        format_bytes(host_mem.avail_phys_bytes),
                        MEMORY_GUARD_EXIT_CODE
                    );
                    termination_exit_code.store(MEMORY_GUARD_EXIT_CODE, Ordering::SeqCst);
                    let _ = job.terminate(MEMORY_GUARD_EXIT_CODE as u32);
                    return;
                }
                MemoryGuardDecision::TerminateHostPressure {
                    task_memory_bytes: used,
                    avail_phys_bytes,
                    min_free_bytes,
                    victim_rank,
                } => {
                    eprintln!(
                        "[bque] Memory Guard: host memory pressure detected (host available {} < floor {}, process tree {}, victim rank #{}); terminating child process tree (exit {}).",
                        format_bytes(avail_phys_bytes),
                        format_bytes(min_free_bytes),
                        format_bytes(used),
                        victim_rank,
                        MEMORY_GUARD_EXIT_CODE
                    );
                    termination_exit_code.store(MEMORY_GUARD_EXIT_CODE, Ordering::SeqCst);
                    let _ = job.terminate(MEMORY_GUARD_EXIT_CODE as u32);
                    return;
                }
            }
        }

        if !cfg.observer
            && !is_frozen
            && let Some(stall_limit) = cfg.stall_timeout_secs
            && stall_secs >= stall_limit
        {
            eprintln!(
                "[bque] Watchdog: task stalled at {:.1}% CPU for {}s (limit {}s); terminating child process tree (exit {}).",
                cpu_pct, stall_secs, stall_limit, WATCHDOG_EXIT_CODE
            );
            termination_exit_code.store(WATCHDOG_EXIT_CODE, Ordering::SeqCst);
            let _ = job.terminate(WATCHDOG_EXIT_CODE as u32);
            return;
        }
    }
}
