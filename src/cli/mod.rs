use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// Default CPU stall timeout in seconds for non-observer `bque run` tasks.
pub const DEFAULT_STALL_TIMEOUT_SECS: u64 = 300;
/// Environment variable overriding the default CPU stall timeout in seconds.
pub const STALL_TIMEOUT_ENV: &str = "BQUE_STALL_TIMEOUT";

/// Parse `--weight` accepting either named tiers (`light`, `medium`, `heavy`)
/// or an explicit integer in `1..=100`.
pub fn parse_weight(raw: &str) -> Result<u32, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "light" => Ok(25),
        "medium" => Ok(50),
        "heavy" => Ok(100),
        other => {
            let val: u32 = other.parse().map_err(|_| {
                format!(
                    "Invalid weight '{}': expected 1-100 or one of 'light' (25), 'medium' (50), 'heavy' (100)",
                    raw
                )
            })?;
            if (1..=100).contains(&val) {
                Ok(val)
            } else {
                Err(format!(
                    "Weight {} out of range: must be between 1 and 100",
                    val
                ))
            }
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "bque",
    about = "Universal build queue, CPU governor, and clean-room benchmark protector for Windows and Linux",
    version,
    long_about = "bque serializes builds and heavy tasks across multiple repositories, adjusts process priorities, throttles CPU usage via Job Objects, and guarantees clean, undisturbed CPU conditions for benchmarks."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Execute a command under global queue budget with priority, yielding, and CPU limits
    Run(RunArgs),

    /// Execute a benchmark under exclusive lock, automatically freezing background builds
    Bench(BenchArgs),

    /// Show current active tasks, budget usage, queue waiters, and observers
    Status(StatusArgs),

    /// Probe host CPU, memory, swap, disk capacity, and recommended build concurrency
    Probe(ProbeArgs),

    /// Manually pause all background builds (e.g. for gaming or interactive profiling)
    Pause(PauseArgs),

    /// Resume paused background builds
    Resume,

    /// Clean dead locks, orphaned waiter records, and zombie state files
    Clean(CleanArgs),

    /// Check for updates or upgrade bque to the latest version
    Update(UpdateArgs),
}

#[derive(Args, Debug)]
pub struct ProbeArgs {
    /// Output host resource profile as machine-readable JSON
    #[arg(long, default_value_t = false)]
    pub json: bool,

    /// Directory path used to measure free disk space (defaults to current working directory)
    #[arg(long)]
    pub path: Option<PathBuf>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LowResourcePolicy {
    Warn,
    Deny,
}

#[derive(Args, Debug)]
pub struct RunArgs {
    /// The command and arguments to execute
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    pub command: Vec<String>,

    /// Human-readable task description (inferred from command if omitted)
    #[arg(short = 'd', long)]
    pub desc: Option<String>,

    /// Process priority class
    #[arg(short = 'p', long, value_enum, default_value = "idle")]
    pub priority: PriorityArg,

    /// Budget weight claimed from the 100-unit host pool (1-100, or light/medium/heavy).
    /// When omitted, scales automatically with host CPU and RAM capacity.
    #[arg(short = 'w', long, value_parser = parse_weight)]
    pub weight: Option<u32>,

    /// Optional mutual-exclusion scope key (never overlaps even when Yielding).
    /// When omitted, derived automatically from CARGO_TARGET_DIR, git common dir, or cwd.
    #[arg(long)]
    pub scope: Option<String>,

    /// Disable automatic per-repo / per-target mutual-exclusion scope
    #[arg(long, default_value_t = false)]
    pub no_scope: bool,

    /// Seconds of sustained low CPU (<5%) before yielding budget to queued waiters
    #[arg(long, default_value_t = 10)]
    pub yield_after: u64,

    /// Disable automatic budget yielding during low-CPU phases
    #[arg(long, default_value_t = false)]
    pub no_yield: bool,

    /// CPU stall watchdog timeout in seconds (exit 124 after N seconds at <0.5% CPU; defaults to 300s or BQUE_STALL_TIMEOUT, 0 disables; ignored for --observer)
    #[arg(long)]
    pub stall_timeout: Option<u64>,

    /// Opt-in hard execution duration limit in seconds (terminates child tree, exit 124)
    #[arg(long)]
    pub max_duration: Option<u64>,

    /// CPU rate limit percentage (1-100) enforced via Windows Job Object soft-cap
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=100))]
    pub cpu_rate: Option<u32>,

    /// Enforce hard CPU rate limit (never exceeds budget, even when system is idle)
    #[arg(long, default_value_t = false)]
    pub hard_cap: bool,

    /// Maximum queue wait timeout in seconds (0 = wait indefinitely)
    #[arg(short = 't', long, default_value_t = 7200)]
    pub timeout: u64,

    /// CPU affinity cores (e.g. '0,1,2,3', '0-3', 'e-cores', or 'p-cores')
    #[arg(long)]
    pub cores: Option<String>,

    /// Observer mode: register in status and apply limits, but do not consume queue budget
    #[arg(long, default_value_t = false)]
    pub observer: bool,

    /// Disable dynamic background CPU governor (keep fixed initial budget)
    #[arg(long, default_value_t = false)]
    pub no_governor: bool,

    /// Working directory for command execution (defaults to current working directory)
    #[arg(long)]
    pub cwd: Option<PathBuf>,

    /// Minimum required logical CPU cores before starting the command
    #[arg(long)]
    pub min_cores: Option<usize>,

    /// Minimum required total RAM in MB before starting the command
    #[arg(long)]
    pub min_ram_mb: Option<u64>,

    /// Policy when host resources are below --min-cores or --min-ram-mb
    #[arg(long, value_enum, default_value = "warn")]
    pub on_low_resource: LowResourcePolicy,
}

#[derive(Args, Debug)]
pub struct BenchArgs {
    /// The benchmark command and arguments to execute
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    pub command: Vec<String>,

    /// Description of the benchmark run
    #[arg(short = 'd', long)]
    pub desc: Option<String>,

    /// Process priority class for benchmark execution
    #[arg(short = 'p', long, value_enum, default_value = "high")]
    pub priority: PriorityArg,

    /// CPU affinity cores (e.g. 'p-cores', '0,1,2,3') to eliminate scheduling jitter
    #[arg(long)]
    pub cores: Option<String>,

    /// Automatically freeze (suspend) running background builds while benchmark executes
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub freeze_builds: bool,

    /// Maximum benchmark run duration in seconds
    #[arg(short = 't', long, default_value_t = 3600)]
    pub timeout: u64,

    /// Working directory for benchmark execution
    #[arg(long)]
    pub cwd: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct StatusArgs {
    /// Output queue state as machine-readable JSON
    #[arg(long, default_value_t = false)]
    pub json: bool,

    /// Continuously refresh and display queue status in real time
    #[arg(short = 'w', long, default_value_t = false)]
    pub watch: bool,
}

#[derive(Args, Debug)]
pub struct PauseArgs {
    /// Optional reason for manual pause
    #[arg(short = 'r', long, default_value = "Manual user pause")]
    pub reason: String,

    /// Keep observer processes (such as dev servers) running instead of freezing them
    #[arg(long, default_value_t = false)]
    pub keep_observers: bool,
}

#[derive(Args, Debug)]
pub struct CleanArgs {
    /// Also drop records whose owner still looks alive (emergency unblock).
    /// Resumes any frozen processes recorded in bench or pause state.
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
    /// Only check if an update is available without performing the update
    #[arg(long, default_value_t = false)]
    pub check: bool,

    /// Force update even if already on the latest version
    #[arg(short = 'f', long, default_value_t = false)]
    pub force: bool,

    /// Specific version or tag to install (e.g. 'v0.1.1')
    #[arg(long)]
    pub tag: Option<String>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityArg {
    Idle,
    BelowNormal,
    Normal,
    High,
}

impl std::fmt::Display for PriorityArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PriorityArg::Idle => write!(f, "Idle"),
            PriorityArg::BelowNormal => write!(f, "BelowNormal"),
            PriorityArg::Normal => write!(f, "Normal"),
            PriorityArg::High => write!(f, "High"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_parser_accepts_tiers_and_numeric_values() {
        assert_eq!(parse_weight("light").unwrap(), 25);
        assert_eq!(parse_weight("medium").unwrap(), 50);
        assert_eq!(parse_weight("heavy").unwrap(), 100);
        assert_eq!(parse_weight("40").unwrap(), 40);
        assert!(parse_weight("0").is_err());
        assert!(parse_weight("101").is_err());
        assert!(parse_weight("tiny").is_err());
    }
}
