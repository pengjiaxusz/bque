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

      # Reuse worktree in place (keep on failure; clean only after final pass)
      if (-not (Test-Path (Join-Path $wtPath ".git"))) {
          git -C $baseRepo fetch origin <branch>
          git -C $baseRepo worktree prune
          git -C $baseRepo worktree add --detach $wtPath FETCH_HEAD
      } else {
          git -C $wtPath fetch origin <branch>
          git -C $wtPath reset --hard FETCH_HEAD
          git -C $wtPath clean -fd -e target
      }

      Set-Location $wtPath
      if (Get-Command bque -ErrorAction SilentlyContinue) {
          bque run -- cargo nextest run --workspace
      } else {
          cargo nextest run --workspace
      }
      if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

      Write-Output "DAGU_STEP_DONE_OK:verify-win"
```

## 4. Shared Cache, Worktree Reuse & Fixed DAG Lifecycle

- **Shared `CARGO_TARGET_DIR` + `sccache` + `bque run --`**:
  - Prefer `pengj-templates-cli worktree target-dir --dir $baseRepo` to reuse the main worktree's warm `target/` cache (fallback: `<ROOT>\.dagu-verify\target\<repo>`). Never create disposable per-PR target directories and never delete the shared target directory.
  - Enable `$env:RUSTC_WRAPPER = "sccache"` when installed, and serialize heavy Rust builds through `bque run --` to prevent starving the host workstation.
- **In-place Worktree Reuse (Keep on Failure, Clean on Pass)**:
  - Pin one worktree path per PR/Issue (`<ROOT>\.dagu-verify\worktrees\<repo>-pr-<num>`).
  - On failure, keep the worktree intact so retries run incremental rebuilds in seconds.
  - Only after all checks pass and the change is delivered, remove the worktree (`git worktree remove --force` + `git worktree prune`).
- **Fixed DAG Name Reuse & Cleanup**:
  - Reuse one fixed DAG name per PR/Issue (e.g., `verify-<repo>-pr-<num>`); update and re-trigger the same DAG on retries instead of creating timestamped duplicates.
  - After final acceptance and delivery, delete the temporary DAG via `DELETE /api/v1/dags/<name>`.

## 5. PC1 Windows + WSL2 Linux Dual-Environment Verification

Run both Windows native and Linux (WSL2 on the same PC1 host) verification inside the same DAG (sequentially or in two steps) to catch cross-platform path, shell, linker (`ld.lld`), and line-ending issues in seconds without waiting for cloud CI:

- **Step 1 (`verify-win`)**: Native Windows `pwsh` step using shared `CARGO_TARGET_DIR` + `sccache` + `bque run --`.
- **Step 2 (`verify-wsl`)**: Invoke `wsl.exe -e bash -lc '...'` from a `shell: pwsh` step (using a persistent WSL-side worktree and shared Linux `CARGO_TARGET_DIR` under `~/dagu-verify/target/<repo>` + `sccache` + `bque run --`), ending with its own sentinel `echo "DAGU_STEP_DONE_OK:verify-wsl"`.

## 6. Remote Formatting Loop & Non-Interactive Windows Session Pitfalls

- **Remote `rustfmt` loop for `rustfmt`-less sandboxes**: When `cargo fmt --all -- --check` fails and the cloud sandbox lacks `rustfmt`, run `cargo fmt --all` directly on PC1 Dagu and emit a unified patch (`git diff`)—or push/sync the branch—then apply it cleanly. **Never** hand-edit formatting line by line from a check diff.
- **Headless / non-interactive Windows service session GPU tests**: Dagu runs inside a non-interactive Windows service session without an interactive desktop. When running GPU or headless L3 tests, explicitly set `$env:UNBOUND_TEST_GPU = "cpu"` (`UNBOUND_TEST_GPU=cpu`) to prevent Vulkan initialization from silently aborting with exit code `0xffffffff`.

<!-- PENGJ_TEMPLATE_END -->