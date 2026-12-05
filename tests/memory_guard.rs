use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Harness {
    dir: PathBuf,
    namespace: String,
}

impl Harness {
    fn new(tag: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "bque_mg_{}_{}_{}",
            tag,
            std::process::id(),
            stamp
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("waiters")).expect("create waiters dir");
        std::fs::create_dir_all(dir.join("observers")).expect("create observers dir");

        Self {
            dir,
            namespace: format!("BqueMgTest_{}_{}_{}", tag, std::process::id(), stamp),
        }
    }

    fn cmd(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_bque"));
        cmd.env("BQUE_STATE_DIR", &self.dir)
            .env("BQUE_MUTEX_NAMESPACE", &self.namespace)
            .env_remove("BQUE_ACTIVE_PID")
            .env_remove("BQUE_MAX_MEMORY")
            .env_remove("BQUE_MIN_FREE_MEMORY");
        cmd
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Child helper invoked by `test_memory_guard_terminates_over_cap_with_exit_137`.
/// Returns immediately when `BQUE_TEST_ALLOC_MB` is unset so normal test runs
/// finish in <1ms without allocating.
#[test]
fn helper_allocate_memory() {
    let Ok(mb_str) = std::env::var("BQUE_TEST_ALLOC_MB") else {
        return;
    };
    let target_mb: usize = mb_str.parse().unwrap_or(24);
    let mut chunks: Vec<Vec<u8>> = Vec::with_capacity(target_mb);
    for _ in 0..target_mb {
        let mut buf = Vec::new();
        if buf.try_reserve_exact(1024 * 1024).is_err() {
            break;
        }
        buf.resize(1024 * 1024, 0u8);
        // Touch every 4 KiB page so Linux faults pages into RSS and Windows commits them.
        for byte in buf.iter_mut().step_by(4096) {
            *byte = 1;
        }
        chunks.push(buf);
        std::thread::sleep(Duration::from_millis(40));
    }
    // Hold the allocation so the 2s monitor observes it and terminates the tree.
    std::thread::sleep(Duration::from_secs(15));
    std::hint::black_box(&chunks);
}

#[test]
fn test_memory_guard_terminates_over_cap_with_exit_137() {
    let harness = Harness::new("over_cap");
    let self_exe = std::env::current_exe().expect("locate current test executable");

    let output = harness
        .cmd()
        .env("BQUE_TEST_ALLOC_MB", "24")
        .args([
            "run",
            "--desc",
            "Memory Cap Test",
            "--max-memory",
            "8M",
            "--min-free-memory",
            "0",
            "--no-scope",
            "--",
        ])
        .arg(&self_exe)
        .args(["--exact", "helper_allocate_memory", "--nocapture"])
        .output()
        .expect("run bque with --max-memory");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(137),
        "expected exit code 137 on memory cap breach, got {:?}; stderr:\n{}",
        output.status.code(),
        stderr
    );
    assert!(
        stderr.contains("Memory Guard") && stderr.contains("per-task memory cap"),
        "expected Memory Guard diagnostic in stderr, got:\n{}",
        stderr
    );
}

#[test]
fn test_memory_guard_allows_task_under_cap() {
    let harness = Harness::new("under_cap");
    let self_exe = std::env::current_exe().expect("locate current test executable");

    let output = harness
        .cmd()
        .env_remove("BQUE_TEST_ALLOC_MB")
        .args([
            "run",
            "--desc",
            "Under Cap Test",
            "--max-memory",
            "256M",
            "--min-free-memory",
            "0",
            "--no-scope",
            "--",
        ])
        .arg(&self_exe)
        .args(["--exact", "helper_allocate_memory"])
        .output()
        .expect("run bque under cap");

    assert!(
        output.status.success(),
        "expected success under cap, got {:?}; stderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}
