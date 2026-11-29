---
status: accepted
---

# CPU-Only Stall Detection Preserving Native TTY Inheritance

Detecting stalled tasks could combine process-tree CPU sampling with stdout/stderr silence tracking. We intentionally detect stalls using process-tree CPU activity alone (combined with an optional `--max-duration` hard ceiling) so child commands keep direct `Stdio::inherit()` TTY attachment. Capturing pipes would break ANSI colors, interactive progress bars, and terminal width detection across compilers and test runners.

## Defaults and Exemptions

- **Default-on for managed runs**: Non-Observer `bque run` tasks default to a `300s` stall timeout (overridable via `BQUE_STALL_TIMEOUT` or `--stall-timeout <secs>`, and disabled with `0`) so hung builds or lock-blocked tests cannot hold queue budget or scopes indefinitely.
- **Observer exemption**: `--observer` tasks (such as dev servers or file watchers that legitimately idle at 0% CPU) never enable stall termination; passing `--stall-timeout` alongside `--observer` logs a warning and is ignored.
- **Freeze-aware accounting**: While `bench_state.json` or `pause_state.json` is active (meaning managed tasks are intentionally suspended), stall timer accumulation pauses so frozen builds are never falsely terminated.

## Considered Options

- **Pipe stdout/stderr for output-silence detection**: Distinguishes silent hangs from printing loops, but breaks native TTY behavior for wrapped build tools.
- **Opt-in only stall detection**: Preserves TTY, but leaves unflagged `bque run` invocations vulnerable to indefinite head-of-line or scope stalls.
- **Default-on process-tree CPU activity + freeze/observer exemptions + optional `--max-duration` (chosen)**: Preserves native TTY output while catching 0%-CPU hangs by default, protecting observers and suspended builds, and supporting exit code `124`.
