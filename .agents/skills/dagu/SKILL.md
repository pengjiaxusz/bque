---
name: dagu
description: >-

  Remote high-performance PC Dagu v2.27+ runner protocol: REST API /api/v1 dispatch, battle-tested PowerShell step templates (shell: pwsh, script, UTF-8 header, working_dir, 0s false-green sentinel), shared CARGO_TARGET_DIR + sccache + bque run --, in-place worktree reuse, fixed DAG lifecycle, and Windows + WSL2 Linux dual-environment verification.
  Triggers: dagu, pc1, remote runner, tailscale funnel, api/v1, wsl2, pwsh, cargo_target_dir, sccache, bque.

---

<!-- PENGJ_TEMPLATE_START -->

# Dagu — High-Performance Remote PC Runner Protocol

Use this skill whenever a high-performance PC Dagu node (e.g., PC1 over Tailscale Funnel) is configured in the session or environment (`~/.config/dagu_url` + `~/.config/dagu_token`). Dagu directly replaces slow cloud CI for both development verification and final acceptance across **Windows + same-machine WSL2 Linux**.

## 1. Authoritative Official Documentation

- Dagu Overview & Architecture: https://docs.dagu.cloud/
- Workflow Specification (DAG YAML v2.27+): https://docs.dagu.cloud/writing-workflows/specs
- REST API Reference (`/api/v1`): https://docs.dagu.cloud/server-api/rest-api

## 2. REST API `/api/v1` Only & Health Probe

- Always call the REST API under **`/api/v1`** with `Authorization: Bearer $DAGU_TOKEN` (never expose raw tokens in logs, commits, or chat; read from `~/.config/dagu_url` and `~/.config/dagu_token` with `chmod 600`).
- **Never** call `/mcp` over a public reverse proxy / Tailscale Funnel (Host-header validation triggers HTTP `403`).
- Probe connectivity before dispatching:

```bash
DAGU_URL=$(cat ~/.config/dagu_url)
DAGU_TOKEN=$(cat ~/.config/dagu_token)
curl -fsS -m 10 "$DAGU_URL/api/v1/health" >/dev/null
curl -fsS -m 10 -H "Authorization: Bearer $DAGU_TOKEN" "$DAGU_URL/api/v1/dags?perPage=1" >/dev/null
```

- **Verified Dagu v2.27+ REST endpoint templates** (always pass `Authorization: Bearer $DAGU_TOKEN`):
  1. **Create / Update DAG spec**: `POST /api/v1/dags` (`{"name":"<name>","spec":"<yaml>"}`) or `PUT /api/v1/dags/{name}/spec` (`{"spec":"<yaml>"}`)
  2. **Start a DAG run**: `POST /api/v1/dags/{name}/start` (returns `dagRunId`)
  3. **Poll run status**: `GET /api/v1/dag-runs/{name}/{runId}`
  4. **Fetch step log (exact route)**: `GET /api/v1/dag-runs/{name}/{runId}/steps/{step}/log?stream=stdout|stderr`
  5. **Delete temporary DAG**: `DELETE /api/v1/dags/{name}`

## 3. Battle-Tested Dagu v2.27+ PowerShell Step Template

Follow these hard rules for every Windows step in Dagu v2.27+:
1. **Mandatory `shell: pwsh` + `script: |`** — **strictly FORBID `command: powershell`** (Windows PowerShell 5.1 mangles UTF-8, mishandles exit codes, and can silently exit `0` in `0s`).
2. **Mandatory `working_dir`** — use `working_dir` (never the deprecated `dir` field).
3. **Mandatory UTF-8 encoding header + `$ErrorActionPreference = "Stop"`** at the top of every `script: |` block.
4. **Mandatory 0-second false-green sentinel marker** — emit a unique sentinel line (e.g., `Write-Output "DAGU_STEP_DONE_OK:<step_name>"`) as the final line after checking `$LASTEXITCODE -eq 0`. When polling results, **verify both `status == "succeeded"` AND that the sentinel string appears in the step log** so silent 0-second false greens are caught immediately.

```yaml
steps:
  - name: verify-win
    working_dir: D:\pengj
    shell: pwsh
    script: |
      [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
      $OutputEncoding = [System.Text.Encoding]::UTF8
      $ErrorActionPreference = "Stop"
      $env:GIT_TERMINAL_PROMPT = "0"
      # Compact build/test output: suppress download/compile/PASS spam while preserving all errors & warnings
      $env:CARGO_TERM_QUIET = "true"
      $env:CARGO_TERM_PROGRESS_WHEN = "never"
      $env:NEXTEST_STATUS_LEVEL = "slow"
      $env:NEXTEST_FINAL_STATUS_LEVEL = "flaky"
      $env:NEXTEST_SHOW_PROGRESS = "none"
      $env:NEXTEST_NO_INPUT_HANDLER = "1"

      $baseRepo = "D:\pengj\<repo>"
      $wtPath   = "D:\pengj\.dagu-verify\worktrees\<repo>-pr-<num>"
      $sharedTarget = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) {
          $d = & pengj-templates-cli worktree target-dir --dir $baseRepo 2>$null
          if ($LASTEXITCODE -eq 0 -and $d) { $d.Trim() } else { "D:\pengj\.dagu-verify\target\<repo>" }
      } else {
          "D:\pengj\.dagu-verify\target\<repo>"
      }
      New-Item -ItemType Directory -Force -Path (Split-Path $wtPath), $sharedTarget | Out-Null
      $env:CARGO_TARGET_DIR = $sharedTarget
      if (Get-Command sccache -ErrorAction SilentlyContinue) { $env:RUSTC_WRAPPER = "sccache" }

      # Fast-fail to cloud CI if host physical available RAM < 3 GiB
      $availKb = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory
      if ($availKb -lt 3145728) { Write-Error "Host available RAM < 3 GiB; aborting Dagu run and falling back to cloud CI."; exit 2 }

      # Reuse worktree in place (keep on failure; clean only after final pass)
      if (-not (Test-Path (Join-Path $wtPath ".git"))) {
          git -C $baseRepo fetch --quiet origin <branch>
          git -C $baseRepo worktree prune
          git -C $baseRepo worktree add --quiet --detach $wtPath FETCH_HEAD
      } else {
          git -C $wtPath fetch --quiet origin <branch>
          git -C $wtPath reset --hard --quiet FETCH_HEAD
          git -C $wtPath clean -fdq -e target
      }

      Set-Location $wtPath
      # Clean modified workspace crates before building with shared CARGO_TARGET_DIR to prevent cross-branch .rmeta pollution
      # cargo clean -p <changed_crate_1> -p <changed_crate_2>
      if (Get-Command bque -ErrorAction SilentlyContinue) {
          bque run -- cargo nextest run --workspace
      } else {
          cargo nextest run --workspace
      }
      $exitCode = $LASTEXITCODE
      if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) {
          & pengj-templates-cli target prune --auto --target-dir $sharedTarget
      }
      if ($exitCode -ne 0) { exit $exitCode }

      Write-Output "DAGU_STEP_DONE_OK:verify-win"
```

## 4. Shared Cache, Worktree Reuse & Fixed DAG Lifecycle

- **Shared `CARGO_TARGET_DIR` + `sccache` + `bque run --`**:
  - Prefer `pengj-templates-cli worktree target-dir --dir $baseRepo` to reuse the main worktree's warm `target/` cache (only fall back to `<ROOT>\.dagu-verify\target\<repo>` when the CLI is absent; never hardcode `.dagu-verify\target\<repo>` when `worktree target-dir` resolves a symlinked repo onto another drive). Never create disposable per-PR target directories and never delete the shared target directory.
  - **Self-Pruning & Host OS Schedule**: Always run `pengj-templates-cli target prune --auto --target-dir <sharedTarget>` at the end of both Windows and WSL2 verification steps (even on test failure, while respecting `.cargo-lock` and the 24h hot-protect window so retries stay incremental). Install the OS-level periodic sweep on the workstation (`pengj-templates-cli target schedule install --root <ROOT>`) so dormant repos and `.dagu-verify/target/*` never silently fill the disk.
  - Enable `$env:RUSTC_WRAPPER = "sccache"` when installed, and serialize heavy Rust builds through `bque run --` to prevent starving the host workstation.
  - **Full-Throttle Concurrency (No Defensive Throttling)**: **Strictly FORBID** hardcoding `CARGO_BUILD_JOBS=1/2/4`, `--build-jobs 1/2`, `-j 4/6`, or `--test-threads=2/4` in Dagu scripts. Leave concurrency unset so Cargo and `cargo-nextest` saturate all host threads; isolate GPU/wall-clock-sensitive tests strictly via `.config/nextest.toml` `test-groups` (`max-threads = 1`), never by throttling the entire build.
  - **Protect Shared `target/` Fingerprints & Prevent `.rmeta` Pollution**: Before running builds/tests against a shared `CARGO_TARGET_DIR`, run `cargo clean -p <changed_workspace_crates>` for the crates modified on the branch to avoid stale cross-branch `.rmeta` mismatches. Never override `CARGO_PROFILE_DEV_DEBUG`, `CARGO_PROFILE_TEST_DEBUG`, or force `$env:RUSTC_WRAPPER = ""`.
  - **Host Low-Memory Fast-Fail**: Before compiling, check host available physical RAM; if `< 3 GiB`, fail fast and route verification to cloud CI instead of thrashing the workstation.
  - **Consolidate `bque run` & Handle `exit 137` Properly**: Group sequential `clippy` + `nextest` commands within one `bque run` invocation instead of fragmenting into 3-4 separate queue waits. If `bque` Memory Guard terminates a run with `exit 137`, **never** slash `--build-jobs 1`—check for concurrent DAGs or WSL2 memory pressure and retry with `--weight heavy` (exclusive slot).
  - **Compact Signal-Only Output (Zero Download/Compile/PASS Noise)**: Always export `CARGO_TERM_QUIET=true`, `CARGO_TERM_PROGRESS_WHEN=never`, `NEXTEST_STATUS_LEVEL=slow`, `NEXTEST_FINAL_STATUS_LEVEL=flaky`, `NEXTEST_SHOW_PROGRESS=none`, `NEXTEST_NO_INPUT_HANDLER=1` (in both Windows `pwsh` and WSL2 `bash`) and pass `--quiet` to `git fetch`/`reset`/`clean`. This suppresses crate download, compile progress, and per-test `PASS` floods while preserving 100% of compiler/clippy/test errors, warnings, slow-test alerts, and the final summary (override ad-hoc with `-v`/`-vv` or `CARGO_TERM_QUIET=false` when debugging).
  - **No Plaintext Secrets in DAG YAML**: Never embed plaintext `GH_TOKEN` or API keys in DAG scripts; reuse the host's authenticated `gh` session or protected local credential files.
- **In-place Worktree Reuse (Keep on Failure, Clean on Pass)**:
  - Pin one worktree path per PR/Issue (`<ROOT>\.dagu-verify\worktrees\<repo>-pr-<num>`). For repositories with **submodules under Windows drive junctions**, replace `git worktree add` with `git clone --shared --no-checkout` + `--reference` (plus submodule init) to avoid worktree/junction path errors.
  - On failure, keep the worktree intact so retries run incremental rebuilds in seconds.
  - Only after all checks pass and the change is delivered, remove the worktree (`git worktree remove --force` + `git worktree prune`).
- **Fixed DAG Name Reuse & Cleanup**:
  - Reuse one fixed DAG name per PR/Issue (e.g., `verify-<repo>-pr-<num>`); update and re-trigger the same DAG on retries instead of creating timestamped duplicates.
  - After final acceptance and delivery, delete the temporary DAG via `DELETE /api/v1/dags/<name>`.

## 5. PC1 Windows + WSL2 Linux Dual-Environment Verification

Run both Windows native and Linux (WSL2 on the same PC1 host) verification inside the same DAG (sequentially or in two steps) to catch cross-platform path, shell, linker (`ld.lld`), and line-ending issues in seconds without waiting for cloud CI:

- **Step 1 (`verify-win`)**: Native Windows `pwsh` step using shared `CARGO_TARGET_DIR` + `sccache` + `bque run --`.
- **Step 2 (`verify-wsl`)**: Wrap the `wsl.exe` invocation inside Windows-side `bque run --scope wsl:<repo> -- wsl.exe -e bash -lc '...'` (because Windows `bque` and WSL2 `bque` maintain separate state directories; wrapping on the Windows side unifies both OSes into one host memory/CPU budget pool and prevents dual-OS `exit 137` collisions). Inside WSL2, use a persistent worktree and shared Linux `CARGO_TARGET_DIR` under `~/dagu-verify/target/<repo>` + `sccache`, ending with its own sentinel `echo "DAGU_STEP_DONE_OK:verify-wsl"`.

## 6. Remote Formatting Loop & Non-Interactive Windows Session Pitfalls

- **Remote `rustfmt` loop for `rustfmt`-less sandboxes**: When `cargo fmt --all -- --check` fails and the cloud sandbox lacks `rustfmt`, run `cargo fmt --all` directly on PC1 Dagu and emit a unified patch (`git diff`)—or push/sync the branch—then apply it cleanly. **Never** hand-edit formatting line by line from a check diff.
- **Headless / non-interactive Windows service session GPU tests**: Dagu runs inside a non-interactive Windows service session without an interactive desktop. When running GPU or headless L3 tests, explicitly set `$env:UNBOUND_TEST_GPU = "cpu"` (`UNBOUND_TEST_GPU=cpu`) to prevent Vulkan initialization from silently aborting with exit code `0xffffffff`.

<!-- PENGJ_TEMPLATE_END -->