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

- **No-Build Environment** (`!CI` and **total RAM `<= 4 GiB`** or **available RAM `< 3 GiB`**):
  - **Strictly FORBID** any command that invokes `rustc` or native compilation (`cargo check`, `cargo clippy`, `cargo test`, `cargo nextest`, `cargo build`, `just check`, `just test`).
  - **Allow locally** only near-zero-cost non-compiling gates: `cargo fmt --check`, `just gate-check` / `pengj-templates-cli gate check`, `pengj-templates-cli gate check-adr`, and commit-title validation.
  - **Route all compilation & tests remotely** using the inverted priority order below (Section 2 → Section 3).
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
- Push the feature branch (or open a Draft PR) so the repository's own `.github/workflows/` runs directly on free GitHub-hosted runners.
- Poll run status (`gh run list --branch <branch>` / `gh pr checks <pr>`).
- On failure, inspect logs (`gh run view <run_id> --log-failed`; when downloading via REST API, **drop the `Authorization` header on 302 redirects**).

### B. Private Repository — Same-Org Public `ci-worker` Fork
- Discover the public CI Worker under the **same GitHub organization/owner** in priority order:
  1. `<org>/ci-worker-<repo>`
  2. `<org>/ci-worker`
- All CI Workers are **zero-diff forks** of `pengjiaxusz/ci-worker` driven exclusively by this repository's `.pengj-templates/ci-worker.toml` (Worker Manifest). Never customize workflow files inside the fork.
- Push the branch first, then choose between **two cloud CI tiers**:
  - **Debug / Iteration Tier**: When fixing an isolated failure, prefer targeted lightweight runs via `gh workflow run ci-run.yml --repo <org>/<worker> -f sha=<sha> -f ref=<branch> -f jobs=<job_id>` (e.g., the affected shard/job) and/or `-f test_filter='<nextest_expr>'` (automatically skips the gate, does not post Commit Statuses, and runs in an independent concurrency group without cancelling other runs), avoiding a full `suite=all` wait on every edit.
  - **Pre-Merge Full Tier**: Once targeted debugging passes, run one full pass right before merge via `repository_dispatch` (`event_type: "run-ci"`, payload `{ sha, base_sha, ref, suite }`) or `gh workflow run ci-run.yml --repo <org>/<worker> -f sha=<sha> -f ref=<branch> -f suite=all` to obtain the complete set of `ci/*` Commit Statuses.
- Poll native Commit Statuses (`ci/*`) on the target repository commit (`GET /repos/<org>/<repo>/commits/<sha>/status`) until all expected contexts settle, and fetch failure logs from the worker run URL when needed.

### C. Lightweight Ad-hoc / Prototype Runs
- Place scratch experiments under `prototypes/` so regular `ci.yml` (`paths-ignore`) and `gate.yml` (`code_changed`) skip full workspace checks automatically.
- **Public Repository**: Trigger `gh workflow run adhoc.yml --ref <branch> -f cmd='<command>'` (optional `-f runner=ubuntu-24.04`, `-f setup_rust=auto`, `-f extra_apt_packages='...'`, `-f upload_paths='...'`). It delegates to `adhoc-run-reusable.yml` with read-only `rust-cache` reuse (`save-if: false`), `persist-credentials: false`, an isolated `adhoc-${{ github.run_id }}` concurrency group, and 1-day validated artifact uploads.
- **Private Repository**: Trigger `gh workflow run adhoc-run.yml --repo <org>/<worker> -f sha=<sha> -f ref=<branch> -f cmd='<command>'` with optional `-f env_preset=<job.id>` to inherit that `[[job]]`'s runner, apt packages, setup commands, env vars, and read-only cache from `.pengj-templates/ci-worker.toml` without touching the main CI matrix or Commit Statuses.


### D. Live Interactive Windows Desktop (Persistent Dual-Monitor Cloud Debugging)
- Use only for exploratory GUI, windowing, focus, DPI, or layout debugging where step-by-step visual inspection and incremental rebuilds avoid repeated cold CI starts (~20% of tasks; keep routine regressions in batch CI / `qa-accept`).
- **Private Repository**: Trigger `live-desktop.yml` on `<org>/<worker>` (`workflow_dispatch` or `repository_dispatch` `run-live-desktop`; supports `env_preset`, `enable_lavapipe=true`, `enable_vdd=true` adding a `1920x1080@60Hz` `\\.\DISPLAY2`, `startup_cmd`, `idle_timeout_minutes=10`, `max_duration_minutes=45`, default `transport=github-relay`).
- **Public Repository**: Call `pengjiaxusz/pengj-templates/.github/workflows/live-desktop-reusable.yml@main` from a manual `workflow_dispatch` caller workflow.
- **Agent Control CLI**: Drive the live session with `live_desktop_client.py --repo <owner/repo> --run-id <id> <wait|status|screenshot|window|input|app|exec|git-sync|shutdown>`. Handshakes and screenshots stay strictly inside the target repository's private draft release (`ci-live-sessions`); always invoke `shutdown` immediately when finished.
<!-- PENGJ_TEMPLATE_END -->