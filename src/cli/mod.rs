use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// Default CPU stall timeout in seconds for non-observer `bque run` tasks.
pub const DEFAULT_STALL_TIMEOUT_SECS: u64 = 300;
/// Environment variable overriding the default CPU stall timeout in seconds.
pub const STALL_TIMEOUT_ENV: &str = "BQUE_STALL_TIMEOUT";
/// Environment variable overriding the optional per-task memory cap.
pub const MAX_MEMORY_ENV: &str = "BQUE_MAX_MEMORY";
/// Environment variable overriding the dynamic host-pressure memory floor.
pub const MIN_FREE_MEMORY_ENV: &str = "BQUE_MIN_FREE_MEMORY";

const KIB: u64 = 1024;
const MIB: u64 = 1024 * KIB;
const GIB: u64 = 1024 * MIB;
const TIB: u64 = 1024 * GIB;

/// Parse a human-readable byte size (e.g. `512M`, `4G`, `2GiB`, `1024K`, `0`).
/// Accepts raw byte counts or binary-unit suffixes (`B`, `K`/`KB`/`KiB`,
/// `M`/`MB`/`MiB`, `G`/`GB`/`GiB`, `T`/`TB`/`TiB`), case-insensitive.
pub fn parse_byte_size(raw: &str) -> Result<u64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Memory size cannot be empty".to_string());
    }

    let split_idx = trimmed
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(trimmed.len());
    let (num_part, unit_part) = trimmed.split_at(split_idx);
    let num_str = num_part.trim();
    if num_str.is_empty() {
        return Err(format!(
            "Invalid memory size '{}': expected a number with optional unit (e.g. 512M, 4G, 2GiB, 0)",
            raw
        ));
    }

    let multiplier: u64 = match unit_part.trim().to_ascii_lowercase().as_str() {
        "" | "b" => 1,
        "k" | "kb" | "kib" => KIB,
        "m" | "mb" | "mib" => MIB,
        "g" | "gb" | "gib" => GIB,
        "t" | "tb" | "tib" => TIB,
        other => {
            return Err(format!(
                "Invalid memory size unit '{}' in '{}': expected B, K/KiB, M/MiB, G/GiB, or T/TiB",
                other, raw
            ));
        }
    };

    if num_str.contains('.') {
        let val: f64 = num_str.parse().map_err(|_| {
            format!(
                "Invalid memory size '{}': expected a non-negative number",
                raw
            )
        })?;
        if !val.is_finite() || val < 0.0 {
            return Err(format!(
                "Invalid memory size '{}': value must be finite and non-negative",
                raw
            ));
        }
        let bytes = val * (multiplier as f64);
        if !bytes.is_finite() || bytes > (u64::MAX as f64) {
            return Err(format!("Memory size '{}' overflows 64-bit byte count", raw));
        }
        Ok(bytes.round() as u64)
    } else {
        let val: u64 = num_str.parse().map_err(|_| {
            format!(
                "Invalid memory size '{}': expected a non-negative integer",
                raw
            )
        })?;
        val.checked_mul(multiplier)
            .ok_or_else(|| format!("Memory size '{}' overflows 64-bit byte count", raw))
    }
}

/// Format a byte count into a compact human-readable binary unit string.
pub fn format_bytes(bytes: u64) -> String {
    if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{} KiB", bytes / KIB)
    } else {
        format!("{} B", bytes)
    }
}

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
    #[command(
        about = "Execute a command under global queue budget with priority, yielding, and CPU limits"
    )]
    Run(RunArgs),

    #[command(
        about = "Execute a benchmark under exclusive lock, automatically freezing background builds"
    )]
    Bench(BenchArgs),

    #[command(about = "Show current active tasks, budget usage, queue waiters, and observers")]
    Status(StatusArgs),

    #[command(
        about = "Probe host CPU, memory, swap, disk capacity, and recommended build concurrency"
    )]
    Probe(ProbeArgs),

    #[command(
        about = "Manually pause all background builds (e.g. for gaming or interactive profiling)"
    )]
    Pause(PauseArgs),

    #[command(about = "Resume paused background builds")]
    Resume,

    #[command(about = "Clean dead locks, orphaned waiter records, and zombie state files")]
    Clean(CleanArgs),

    #[command(about = "Check for updates or upgrade bque to the latest version")]
    Update(UpdateArgs),
}

#[derive(Args, Debug)]
pub struct ProbeArgs {
    #[arg(
        long,
        default_value_t = false,
        help = "Output host resource profile as machine-readable JSON"
    )]
    pub json: bool,

    #[arg(
        long,
        help = "Directory path used to measure free disk space (defaults to current working directory)"
    )]
    pub path: Option<PathBuf>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LowResourcePolicy {
    Warn,
    Deny,
}

#[derive(Args, Debug)]
pub struct RunArgs {
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "The command and arguments to execute"
    )]
    pub command: Vec<String>,

    #[arg(
        short = 'd',
        long,
        help = "Human-readable task description (inferred from command if omitted)"
    )]
    pub desc: Option<String>,

    #[arg(
        short = 'p',
        long,
        value_enum,
        default_value = "below-normal",
        help = "Process priority class (defaults to below-normal so Windows 11 hybrid CPUs use P-cores + E-cores while still yielding to foreground apps)"
    )]
    pub priority: PriorityArg,

    #[arg(
        short = 'w',
        long,
        value_parser = parse_weight,
        help = "Budget weight claimed from the 100-unit host pool (1-100, or light/medium/heavy). When omitted, scales automatically with host CPU and RAM capacity"
    )]
    pub weight: Option<u32>,

    #[arg(
        long,
        help = "Optional mutual-exclusion scope key (never overlaps even when Yielding). When omitted, derived automatically from CARGO_TARGET_DIR, git common dir, or cwd"
    )]
    pub scope: Option<String>,

    #[arg(
        long,
        default_value_t = false,
        help = "Disable automatic per-repo / per-target mutual-exclusion scope"
    )]
    pub no_scope: bool,

    #[arg(
        long,
        default_value_t = 10,
        help = "Seconds of sustained low CPU (<5%) before yielding budget to queued waiters"
    )]
    pub yield_after: u64,

    #[arg(
        long,
        default_value_t = false,
        help = "Disable automatic budget yielding during low-CPU phases"
    )]
    pub no_yield: bool,

    #[arg(
        long,
        help = "CPU stall watchdog timeout in seconds (exit 124 after N seconds at <0.5% CPU; defaults to 300s or BQUE_STALL_TIMEOUT, 0 disables; ignored for --observer)"
    )]
    pub stall_timeout: Option<u64>,

    #[arg(
        long,
        help = "Opt-in hard execution duration limit in seconds (terminates child tree, exit 124)"
    )]
    pub max_duration: Option<u64>,

    #[arg(
        long,
        value_parser = parse_byte_size,
        help = "Optional per-task process-tree memory cap (e.g. '512M', '4G', '2GiB', '0' disables; env BQUE_MAX_MEMORY; exit 137)"
    )]
    pub max_memory: Option<u64>,

    #[arg(
        long,
        value_parser = parse_byte_size,
        help = "Host available RAM floor for dynamic memory-pressure guard (e.g. '1G', '2GiB', '0' disables; defaults to 512 MiB plus OS pressure signals or BQUE_MIN_FREE_MEMORY; ignored for --observer; exit 137)"
    )]
    pub min_free_memory: Option<u64>,

    #[arg(
        long,
        value_parser = clap::value_parser!(u32).range(1..=100),
        help = "CPU rate limit percentage (1-100) enforced via Windows Job Object soft-cap"
    )]
    pub cpu_rate: Option<u32>,

    #[arg(
        long,
        default_value_t = false,
        help = "Enforce hard CPU rate limit (never exceeds budget, even when system is idle)"
    )]
    pub hard_cap: bool,

    #[arg(
        short = 't',
        long,
        default_value_t = 7200,
        help = "Maximum queue wait timeout in seconds (0 = wait indefinitely)"
    )]
    pub timeout: u64,

    #[arg(
        long,
        help = "CPU affinity cores (e.g. '0,1,2,3', '0-3', 'e-cores', or 'p-cores')"
    )]
    pub cores: Option<String>,

    #[arg(
        long,
        default_value_t = false,
        help = "Observer mode: register in status and apply limits, but do not consume queue budget"
    )]
    pub observer: bool,

    #[arg(
        long,
        default_value_t = false,
        help = "Disable dynamic background CPU governor (keep fixed initial budget)"
    )]
    pub no_governor: bool,

    #[arg(
        long,
        help = "Working directory for command execution (defaults to current working directory)"
    )]
    pub cwd: Option<PathBuf>,

    #[arg(
        long,
        help = "Minimum required logical CPU cores before starting the command"
    )]
    pub min_cores: Option<usize>,

    #[arg(
        long,
        help = "Minimum required total RAM in MB before starting the command"
    )]
    pub min_ram_mb: Option<u64>,

    #[arg(
        long,
        value_enum,
        default_value = "warn",
        help = "Policy when host resources are below --min-cores or --min-ram-mb"
    )]
    pub on_low_resource: LowResourcePolicy,
}

#[derive(Args, Debug)]
pub struct BenchArgs {
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "The benchmark command and arguments to execute"
    )]
    pub command: Vec<String>,

    #[arg(short = 'd', long, help = "Description of the benchmark run")]
    pub desc: Option<String>,

    #[arg(
        short = 'p',
        long,
        value_enum,
        default_value = "high",
        help = "Process priority class for benchmark execution"
    )]
    pub priority: PriorityArg,

    #[arg(
        long,
        help = "CPU affinity cores (e.g. 'p-cores', '0,1,2,3') to eliminate scheduling jitter"
    )]
    pub cores: Option<String>,

    #[arg(
        long,
        default_value_t = true,
        action = clap::ArgAction::Set,
        help = "Automatically freeze (suspend) running background builds while benchmark executes"
    )]
    pub freeze_builds: bool,

    #[arg(
        short = 't',
        long,
        default_value_t = 3600,
        help = "Maximum benchmark run duration in seconds"
    )]
    pub timeout: u64,

    #[arg(long, help = "Working directory for benchmark execution")]
    pub cwd: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct StatusArgs {
    #[arg(
        long,
        default_value_t = false,
        help = "Output queue state as machine-readable JSON"
    )]
    pub json: bool,

    #[arg(
        short = 'w',
        long,
        default_value_t = false,
        help = "Continuously refresh and display queue status in real time"
    )]
    pub watch: bool,
}

#[derive(Args, Debug)]
pub struct PauseArgs {
    #[arg(
        short = 'r',
        long,
        default_value = "Manual user pause",
        help = "Optional reason for manual pause"
    )]
    pub reason: String,

    #[arg(
        long,
        default_value_t = false,
        help = "Keep observer processes (such as dev servers) running instead of freezing them"
    )]
    pub keep_observers: bool,
}

#[derive(Args, Debug)]
pub struct CleanArgs {
    #[arg(
        long,
        default_value_t = false,
        help = "Also drop records whose owner still looks alive (emergency unblock). Resumes any frozen processes recorded in bench or pause state"
    )]
    pub force: bool,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
    #[arg(
        long,
        default_value_t = false,
        help = "Only check if an update is available without performing the update"
    )]
    pub check: bool,

    #[arg(
        short = 'f',
        long,
        default_value_t = false,
        help = "Force update even if already on the latest version"
    )]
    pub force: bool,

    #[arg(long, help = "Specific version or tag to install (e.g. 'v0.1.1')")]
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
    fn run_defaults_to_below_normal_priority() {
        let cli = Cli::try_parse_from(["bque", "run", "--", "echo", "hello"]).expect("parse cli");
        match cli.command {
            Commands::Run(args) => assert_eq!(args.priority, PriorityArg::BelowNormal),
            other => panic!("expected Run command, got {:?}", other),
        }
    }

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

    #[test]
    fn byte_size_parser_handles_units_zero_and_errors() {
        assert_eq!(parse_byte_size("0").unwrap(), 0);
        assert_eq!(parse_byte_size("0G").unwrap(), 0);
        assert_eq!(parse_byte_size("1024").unwrap(), 1024);
        assert_eq!(parse_byte_size("1024K").unwrap(), 1024 * 1024);
        assert_eq!(parse_byte_size("512M").unwrap(), 512 * 1024 * 1024);
        assert_eq!(parse_byte_size("512mib").unwrap(), 512 * 1024 * 1024);
        assert_eq!(parse_byte_size("4G").unwrap(), 4 * 1024 * 1024 * 1024);
        assert_eq!(parse_byte_size("2GiB").unwrap(), 2 * 1024 * 1024 * 1024);
        assert_eq!(parse_byte_size("1.5G").unwrap(), 1536 * 1024 * 1024);
        assert!(parse_byte_size("").is_err());
        assert!(parse_byte_size("-5M").is_err());
        assert!(parse_byte_size("512X").is_err());
        assert!(parse_byte_size("abc").is_err());
    }

    #[test]
    fn format_bytes_outputs_readable_units() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(4 * 1024), "4 KiB");
        assert_eq!(format_bytes(16 * 1024 * 1024), "16.0 MiB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.00 GiB");
    }
}
