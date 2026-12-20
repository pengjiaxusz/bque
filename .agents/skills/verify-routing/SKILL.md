---
name: verify-routing
description: >-

  Verification routing across local machines, low-memory No-Build virtual environments, high-performance remote PC Dagu runners (default when configured: Windows + WSL2 Linux, skipping slow cloud CI), public GitHub Actions CI, private same-org ci-worker forks, and lightweight ad-hoc / prototype runs. Enforces strict No-Build guardrails (RAM <= 4 GiB or avail < 3 GiB: forbid local cargo check/clippy/test).
  Triggers: verify, check, test, ci, ci-worker, adhoc, prototype, low memory, no-build, sandbox, remote ci, dagu, pc1, github actions.

---

<!-- PENGJ_TEMPLATE_START -->

# Verify Routing — Environment Tiers, Dagu-First & Cloud CI Fallback

Route build and test verification by **execution environment resources**, **available high-performance Dagu runner**, and **repository visibility**, preventing OOM/disk exhaustion in lightweight sandboxes while keeping iteration fast and reproducible.

## 1. Environment Probe & No-Build Guardrail

Before running any build or test command in an unfamiliar or virtualized environment, probe system resources (prefer `pengj-templates-cli doctor` / `pengj-templates-cli setup --dry-run`; fallback to `free -m` and `df -h .`):

- **Cloud Sandbox / No-Build Environment** (`PENGJ_CLOUD_SANDBOX=1`, or `!CI` and **CPU `<= 2` cores** or **total RAM `<= 4 GiB`** or **available RAM `< 3 GiB`**):
  - **Strictly FORBID ALL local builds, tests, AND checks**: never run `cargo check`, `cargo clippy`, `cargo test`, `cargo nextest`, `cargo build`, `cargo fmt --check`, `rustfmt`, `rustc`, `just check`, `just test`, `just gate-check`, or any local test/lint runner on the VM (in `pengj-cloud-agent` sandboxes these commands are hard-blocked with exit code `126`).
  - **Local VM is strictly for reading, editing code, and Git operations**.
  - **Route ALL checks, compilation, and tests remotely** using the Warm DevBox Pool (`devbox --run-id <RUN_ID> sync-exec --workdir . "<cmd>"`) or the priority order below (Section 2 → Section 3).
- **Tight-Disk Ephemeral Environment** (RAM > 4 GiB, available disk `< 20 GiB`):
  - Keep incremental compilation disabled (`CARGO_INCREMENTAL=0`, configured automatically by `pengj-templates-cli setup`), avoid full workspace builds on large repos, and prefer Dagu or remote CI for heavy workspaces.
- **Standard Workstation / High-Spec Runner** (RAM > 4 GiB, ample disk):
  - Run `just check` / `just test` / `cargo nextest run` locally as usual (with `bque run --` when enabled).

## 2. Primary Remote Route: High-Performance PC Dagu (Default When Configured)

- **Whenever the session or environment provides a high-performance PC Dagu node** (e.g., PC1 via `~/.config/dagu_url` + `~/.config/dagu_token`), **both development verification and final acceptance default to Dagu (Windows + same-machine WSL2 Linux), directly skipping slow cloud CI**.
- Follow the `dagu` skill strictly: REST API `/api/v1`, `shell: pwsh` + `script: |` + UTF-8 header + `working_dir` + 0-second false-green sentinel, shared `CARGO_TARGET_DIR` + `sccache` + `bque run --` (full host concurrency—never hardcode `-j 1/2` or `--test-threads=2/4`, never tamper with shared `target/` debug/wrapper flags, wrap `verify-wsl` in Windows `bque`, and never embed plaintext `GH_TOKEN`), in-place worktree reuse (keep on failure, clean on pass), and fixed DAG name reuse + cleanup.
- **Branch Protection Pass-Through Only**: Only when the target repository has GitHub **hard branch protection** requiring `ci/*` status checks should you trigger cloud CI **once right before merge** (after Dagu is already green) to obtain the required merge status check.

## 3. Fallback Route: Cloud CI by Repository Visibility (When No Dagu Node Is Available)

When no Dagu node is configured (or when obtaining a required `ci/*` branch-protection check after Dagu passes), determine repository visibility (`gh repo view --json isPrivate -q .isPrivate` or GitHub API):

### A. Public Repository — Native GitHub Actions CI
- Unified zero-dependency CLI helper: `python3 .agents/skills/verify-routing/scripts/ci-ctl.py` (`dispatch` / `wait` / `fail-log` / `check-status`; reads `GH_TOKEN` or `~/.config/gh_token`).
- Push the feature branch (or open a Draft PR) so `.github/workflows/` runs on free GitHub-hosted runners. If a `pull_request` run hits `startup_failure` or stays `queued` with `jobs=[]` for >5 minutes, re-trigger via `workflow_dispatch` (`ci-ctl.py dispatch`).
- Poll run status with a **single-poll cap of `<= 240s`** (`ci-ctl.py wait --timeout 240`, short-circuiting after 30s if no run appears).
- On failure, inspect logs via `ci-ctl.py fail-log <job_id>` (or `gh run view <run_id> --log-failed`; REST API log downloads **must drop `Authorization` on 302 redirects**).

### B. Private Repository — Same-Org Public `ci-worker` Fork
- Discover the public CI Worker under the **same GitHub organization/owner** in priority order:
  1. `<org>/ci-worker-<repo>`
  2. `<org>/ci-worker`
- All CI Workers are **zero-diff forks** of `pengjiaxusz/ci-worker` driven exclusively by this repository's `.pengj-templates/ci-worker.toml` (Worker Manifest). Never customize workflow files inside the fork.
- **Auto-Sync Downstream Forks on Upstream `pengjiaxusz/ci-worker` Merge**: Whenever new commits land on `pengjiaxusz/ci-worker` `main`, without waiting for user prompting, the Agent MUST immediately enumerate all downstream forks via `gh api repos/pengjiaxusz/ci-worker/forks --jq '.[].full_name'` and fast-forward sync every fork to upstream `main` via `gh api -X POST repos/<fork>/merge-upstream -f branch=main`.
- Push the branch first, then choose between **two cloud CI tiers**:
  - **Debug / Iteration Tier**: During iteration, run `jobs=gate` or the affected partition first via `ci-ctl.py dispatch --private --jobs <gate|partition>` (or `--test-filter '<nextest_expr>'`; skips full matrix and runs in an independent concurrency group), avoiding a full `suite=all` wait on every edit.
  - **Pre-Merge Full Tier**: Once targeted runs are green, **sync `origin/main` first** and run a single `suite=all` pass via `ci-ctl.py dispatch --private --suite all` (or `repository_dispatch` `run-ci`) to obtain the complete set of `ci/*` Commit Statuses.
- Poll with a **single-poll cap of `<= 240s`** (`ci-ctl.py wait --mode status --timeout 240`); before merging a private repo without native branch protection, run `ci-ctl.py check-status <sha>` to confirm all `ci/*` contexts are green. Fetch failure logs via `ci-ctl.py fail-log <job_id> --repo <org>/<worker>`.
- **Private Repos with GitHub Actions Disabled (`statusCheckRollup=[]`)**: Private repositories that have GitHub Actions disabled always return `statusCheckRollup=[]` (empty check-runs). Never poll `check-runs` on such repos; rely on `ci-worker` hot workers (`devbox` / `ci-worker` Commit Statuses) plus static gates.

### C. Lightweight Ad-hoc / Prototype Runs
- Place scratch experiments under `prototypes/` so regular `ci.yml` (`paths-ignore`) and `gate.yml` (`code_changed`) skip full workspace checks automatically.
- **Public Repository**: Trigger `gh workflow run adhoc.yml --ref <branch> -f cmd='<command>'` (optional `-f runner=ubuntu-24.04`, `-f setup_rust=auto`, `-f extra_apt_packages='...'`, `-f upload_paths='...'`). It delegates to `adhoc-run-reusable.yml` with read-only `rust-cache` reuse (`save-if: false`), `persist-credentials: false`, an isolated `adhoc-${{ github.run_id }}` concurrency group, and 1-day validated artifact uploads.
- **Private Repository**: Trigger `gh workflow run adhoc-run.yml --repo <org>/<worker> -f sha=<sha> -f ref=<branch> -f cmd='<command>'` with optional `-f env_preset=<job.id>` to inherit that `[[job]]`'s runner, apt packages, setup commands, env vars, and read-only cache from `.pengj-templates/ci-worker.toml` without touching the main CI matrix or Commit Statuses.

### D. Cross-Platform Warm DevBox Pool (Live DevBox & Interactive Desktop)
- **Preferred cloud execution model** replacing slow cold-start PR/push heavy CI for iterative Rust development, incremental test loops, and Linux/Windows GUI acceptance.
- **Dual-Platform & Desktop Modes**:
  - `os_mode=linux`, `enable_desktop=false` (fast headless default, ~25s ready on `ubuntu-24.04`).
  - `os_mode=linux`, `enable_desktop=true` (`Xvfb` 1920x1080 + `openbox` + Mesa Lavapipe + `xdotool`/`wmctrl`/`scrot`).
  - `os_mode=windows`, `enable_desktop=true` (Lavapipe Vulkan 1.3 + VDD 1080p secondary monitor on `windows-2025`; set `enable_desktop=false` for build-only).
  - Always enforces `CARGO_INCREMENTAL=1` and disables `RUSTC_WRAPPER=sccache` during builds so consecutive edits compile incrementally.
- **Standard Agent Closed Loop** (unified via `devbox ...`, equivalent to `live_desktop_client.py --federated ...`; when passing `--repo <owner/repo>` explicitly, target the business repository and never `<org>/ci-worker`):
  1. **Acquire**: Run `pool-list` / `acquire --owner <agent-id> --os <linux|windows> --desktop <true|false>` (pass `--prefer-run-id <RUN_ID>` for sticky reuse of the warm worker holding your hot `target/` cache) to atomically lease an `idle` warm worker (0s cold start). If none is idle, dispatch `live-desktop.yml` (public repo) or `<org>/<worker>` `live-desktop.yml` (private repo), respecting an **org-wide soft cap of 8-10 concurrent workers** (leaving headroom under GitHub Free's 20-concurrency limit).
  2. **1-Round-Trip Incremental Iterate & Verify (Preferred)**: Use `devbox --run-id <RUN_ID> sync-exec --workdir . "<cmd>"` (or `live_desktop_client.py --federated --run-id <RUN_ID> sync-exec --workdir . "<cmd>"`). It packs local tracked diffs + unpushed commits + untracked new files into a gzipped delta, uses the local handshake & sticky transport cache (0 GitHub API calls per command), idempotently syncs the remote workspace (touching only dirty files so unchanged file mtimes and `target/` stay 100% hot), and executes the check/test command in **one single round-trip**—no WIP `git push` required. Use `sync git_ref`, `fs`, and GUI commands (`screenshot`, `burst-shot`, `window`, `input`, `app`) as needed.
  3. **In-Place Merge & Final Check**: Before merging to `main`, run `sync merge_main` (enforces `git status --porcelain` cleanliness check) on the live worker and pass final tests there.
  4. **Hold Across Verify↔Fix Loops, Release Only at Closure (Not Destroy)**: Keep the same acquired worker lease continuously across the entire integration PR's `Verify ↔ Fix` loop (**NEVER** release after a single test run and re-acquire on the next fix round, which risks losing the warm `target/` cache). Only when final verification is all-green and ready to close—or before a wave-boundary `【auto-resume】` / user `handoff`—call `release --owner <agent-id>` to auto-clean source changes (`git reset --hard && git clean -fd`) while **preserving `target/`**, returning the worker to `idle`. Use `shutdown` only when intentionally scaling down.
  5. **Thin-Entry Boot & Anti-Misuse Red Line**: `live-desktop.yml` is strictly a **thin fast-boot entry** (no `startup_cmd`—never put compilation, dependency install, or tests into runner boot); wait for `Session READY` first, then run all builds, setup, `clippy`, and `nextest`/`test` inside the warm worker via `acquire -> git-sync -> exec -> release`. Never shrink `idle_timeout_minutes` below 15m or raw-`cancel` the workflow (`transport=auto` keeps ETag `github-relay` active as seamless fallback whenever `cloudflared` is unreachable).
  6. **Local-Only Code Edits & GitHub REST API Quota Discipline**:
     - **Local Single Source of Truth & One-Shot Formatting**: Edit all committed code, test, and config changes locally in the sandbox and sync them in one shot via `devbox sync-exec` (gzipped `git diff --binary` + untracked `.tar.gz`, up to 8 MiB raw each); apply formatting fixes directly via `devbox --run-id <ID> fmt-diff` (or save to `~/.cache/autopilot/<run-slug>/fmt.patch` for local `git apply`), reserving `devbox exec` strictly for ephemeral non-committed diagnostic probes under `/tmp/`. Use `rg` (or `git grep` fallback when `rg` is unavailable) for fast local zero-compile symbol verification.
     - **Minimize `call_bridge` Round-Trips to Protect GitHub REST API Quota**: Under `cloudflared` with cached handshake, `devbox sync-exec` consumes **0 GitHub REST API requests**; when falling back to `github-relay`, **every** `devbox` round-trip consumes ~3–4 REST API calls (command upload + response download + asset cleanup). Always batch related local file edits first, then run **one** `devbox sync-exec` with a compound check/test command (e.g., `clippy` + targeted `nextest`) instead of splitting `fs write` x N, `sync` + `exec`, or multiple remote patch retries. Reserve `git push` + `sync git_ref` for deltas exceeding 8 MiB (or milestone checkpoints to advance `@{u}` and avoid re-uploading large historical diffs).
- **Lifecycle & Cache Hygiene**: Smart idle auto-shutdown defaults to **20 minutes** (paused during active `exec`, adjustable via `set-idle-timeout`); soft duration limit defaults to **330 minutes (5.5h)** entering `draining` (`max_duration_reached: true`) for clean handoff; exit stage (`if: always()`) writes back only `Cargo.lock`-hashed third-party Cargo dependency caches and never caches workspace `incremental/` directories.

### E. Three-Beat Verification Rhythm (PR Fast Gate + Scheduled Full Sweep)
- **Beat 1 — Inner Loop (5-15s)**: Run targeted `cargo nextest run --no-tests=fail --profile fast -p <crate> -E 'test(<module>)'` inside the warm DevBox during edit-debug cycles (always pass `--no-tests=fail` on filtered `cargo nextest run` invocations so misspelled filters never silently pass with `0 tests run`).
  - **Single-Ticket Breaking Symbol/Constant Rule**: Whenever a ticket removes or renames public enum variants or changes global count constants, run `cargo check -p <crate> --tests` together with `rg` (or `git grep` fallback) zero-reference verification across the repository before leaving the inner loop.
- **Beat 2 — PR Fast Gate (30-90s)**: Before pushing/merging a PR, prefer repo-provided dependency-closure commands (e.g., `just test-affected-closure` when available) or `just test-pr` (exact affected crates + optional `[[module_filter]]` under `[profile.pr]`, skipping `slow_`/`gui_`/`e2e_` while auto-running PR-modified test files via `default`) instead of hand-assembling `-p <crate>` lists, together with `just clippy-affected` + `cargo fmt --all -- --check` + `just gate-check`. Run `pengj-templates-cli target prune --auto --dir .` on worker release when disk pressure rises so hot dependency caches stay intact.
- **Beat 3 — Background Scheduled Full Sweep (every 30m, zero wait)**: `scheduled-full-sweep.yml` checks `CI_FULL_GREEN_SHA` first (exiting in ~5s when unchanged) and fans out full headless + GUI + E2E suites across parallel workers when new commits land on the default branch. Open `ci:main-red` issues signal main-branch regressions to active agents.


<!-- PENGJ_TEMPLATE_END -->
