# Worker Execution Playbook (Subagent-Only Reference)

> **Audience**: Delegated execution subagents (`Scout`, `Planner`, `Implementer`, `Integrator / Ops`, `Merger`, `Verifier`, `Visual Verifier`, `Downstream Propagator`) ONLY. **`Go Commander` MUST NOT read or run commands from this file directly**—pass this file's path as a pointer in subagent dispatches.

## 1. `Scout` / `Integrator / Ops` — Hygiene & Topology Scans

- **Repo hygiene / stale PR / `ci:main-red` sweep**: run `repo-hygiene-scan.mjs --json`, write full findings to `~/.cache/go/<run-slug>/`, and return a `<= 15`-line receipt.
- **Federated downstream discovery**: run `node .agents/skills/go/scripts/discover-dependents.mjs --upstream <owner/repo> --markdown` and apply pre-dispatch filtering per `references/cross-repo-topology.md`.

## 2. `Planner` / `Integrator / Ops` — Issue Normalization & Local Preflight

- Before branching or coding, create every primary Issue via `gh-issue-ops.mjs create-issue` (or `create-ticket`, **never** raw `gh issue create`) with zero-network fail-fast preflight (`--sub-ticket` for child tickets, `--draft` only for unfinalized QA drafts).
- Immediately verify with `verify-spec --spec <N>` or `verify-issue --issue <N> --expect-status "In progress"`, or normalize an existing bare issue in place (`## Original Idea` preserved, zero concrete source paths outside allowed fences/sections, managed label, `--assignee @me`, Status `In progress`).
- Batch Spec + child ticket creation, native linking, status transitions (`In progress` / `In review` / `Done`), and `verify-spec` inside **one `set -e` aggregate script** (never serial `gh` calls). For multi-phase / multi-wave initiatives, use `ensure-milestone` + `--milestone` on the parent map/spec (sub-tickets auto-inherit on `create-issue --parent` / `link-sub-issue`) and query actionable tickets via `gh-issue-ops.mjs frontier --milestone "<title>"` (or `--spec <N>`).

## 3. `Implementer` / `Fixer` — Code-Only Parallel Slices & Pre-Push Rebase

- Work strictly inside an isolated git worktree and disjoint file boundaries.
- During concurrent multi-subagent coding waves, `Implementer` MUST stay **code-only** (local zero-compile static checks only; **NEVER** acquire a devbox or run remote builds/tests individually).
- Always run `git fetch && git rebase` onto the target branch tip before `git push`.

## 4. `Integrator / Ops` — Integration Branch, Draft PR & Persistent Hot-Worker Lease

- Merge conflict-free slice branches onto the integration branch (if merge conflicts arise, report to `Go Commander` to dispatch `Merger` or bounce drift rebases back to the owning `Implementer`).
- Open the Draft PR linking closing references for the parent Spec and all child tickets; when changes match `.github/visual-manifest.toml` `ui_paths`, include visual evidence or `[skip-visual: <reason>]` in the initial PR body.
- Acquire **one** warm worker for the unified `Verify ↔ Fix` cycle via `devbox acquire --owner <run-owner> ...` and return `run_id` + `owner` in the receipt to `Go Commander`.
- Keep the lease continuously across the entire cycle; release via `devbox release` ONLY when verification is all-green and ready to close, or on wave-boundary checkpoint handover / user `handoff`.

## 5. `Verifier` — Remote Build, Lockfile & Rebase Verification

- Receive `run_id` and `owner` from `Go Commander`; **NEVER** call `devbox release` between rounds.
- Run compilation, clippy/fmt (`devbox fmt-diff`), and targeted/full tests per `verify-routing` (Dagu Windows + WSL2 Linux when configured, cloud CI only for hard `ci/*` branch protection; otherwise Warm DevBox / Actions CI / `ci-worker`).
- **Rust `Cargo.lock` Gate**: Whenever a Rust repo PR touches `Cargo.toml`, `*/Cargo.toml`, or `submodules/*`, confirm `cargo metadata --locked --format-version 1 >/dev/null` (or `devbox lock-sync --check`) passes on the hot worker before merging.
- **Post-Rebase Re-Verify Gate**: Whenever a PR undergoes `git rebase origin/<default_branch>` and upstream had new commits, re-verify the affected test subset on the hot worker before merging.

## 6. `Visual Verifier` — UI Freeze Visual Acceptance Gate

- Run **ONLY after UI code is frozen** (no pending UI `Fixer` edits) so visual evidence matches the final merged HEAD SHA.
- Confirm `gate.yml` `check-visual` green (or `pengj-templates-cli gate check-visual` locally) on the non-draft PR.
- Attach real-app pixel screenshots (`user-attachments`) from the branch's actual compiled binary (HTML prototype links or bare Issue numbers do not count; never self-exempt under "non-blocking").
- Write raw `user-attachments` bare URLs into `visual-evidence.md` (single source of truth; never rely on natural-language receipts), post the 4-section Visual Closure Brief on UI parent `spec` closure, and delegate gallery updates to `visual-boards` (details in `references/tier-workflows.md` §3).

## 7. `Integrator / Ops` — Hard Merge Gate, `MERGED` Double-Check & Branch Cleanup

- Mark PR Ready for Review and merge into the dynamically detected default branch (linear `rebase`/`squash` preferred; batch multi-PR waves in one `set -e` script).
- **Mandatory Post-Merge Verification**: Confirm `gh pr view <N> --json state,mergedAt -q '.state == "MERGED"'` (or REST `.merged == true`) **before** closing the primary Issue or setting Status `Done`.
- Run `gh-issue-ops.mjs cleanup-merged-branches --pr <N>` and confirm `verify-issue --issue <N> --expect-status Done` (or `verify-spec --spec <N>`) passes. When a phase/wave Milestone reaches 0 open issues, close it via `gh-issue-ops.mjs close-milestone --milestone "<title>"`.