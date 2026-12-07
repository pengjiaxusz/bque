---
status: accepted
---

# Adaptive Default Weight and Automatic Per-Repository Scope

Hardcoding `--weight heavy` (100) serializes all default `bque run` invocations even on high-core, high-memory hosts, while naive default parallelism would collide on shared `CARGO_TARGET_DIR` directories across git worktrees of the same repository. We derive the default task weight from host CPU and RAM (`slots = min(cores / 4, ram_gb / 12).max(1)` with no upper slot cap, `weight = (100 / slots).max(1)`, gated by a 70% live host CPU threshold and a `max(25% RAM, 4 GiB)` available-memory admission floor when other tasks are active), and automatically derive a mutual-exclusion `Scope` from `CARGO_TARGET_DIR`, git common directory, or `cwd` unless `--scope` or `--no-scope` is specified.

## Considered Options

- **Keep fixed `heavy` (100) default**: Safe for shared `target/`, but leaves multi-core hosts underutilized when building independent repositories.
- **Per-worktree isolated `target/` directories**: Enables same-repo parallelism, but multiplies Rust build disk usage and loses incremental cache sharing.
- **Adaptive default weight + automatic repo/target `Scope` (chosen)**: Preserves shared-`target/` caching and single-task 100% soft-cap performance while enabling cross-repository parallelism scaled to host capacity.
