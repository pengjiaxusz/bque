# Federated Cross-Repo Topology & Cascading Merge (Go Reference)

Treat all accessible repositories across the user's personal account and organizations as **one unified engineering ecosystem**.

## 0. Event-Driven Urgency Classifier & Deferred Accumulation (Zero Cron, Zero Manual Trigger)

Not every upstream merge warrants an immediate full-fleet cascade. Classify every upstream merge automatically before cascading:
1. **Immediate Full Cascade (Push Now)**: Mandatory when ANY of the following holds:
   - Breaking API/schema/template changes or sentinel/protocol changes that downstream consumers must adopt immediately;
   - Cross-repo bug fixes, CI/gate blockers, security/privacy fixes, or high-impact workflow rules with immediate value;
   - Zero-cost fast-forward fork syncs (`ci-worker`);
   - **Accumulation Auto-Flush triggered**: deferred upstream commits since the last full cascade have reached **>= 5 commits** OR **>= 14 days**.
2. **Deferred Accumulation (Hold Upstream, No Immediate Cascade)**: Minor wording/prompt polish, niche skill tweaks, docs/comments, or 100% backward-compatible additive helpers with no urgent consumer. Stop cleanly after merging upstream—these commits accumulate naturally on upstream's default branch and are absorbed automatically via **3 zero-cron, zero-manual events**:
   - **Lazy Pull on Touch**: Whenever any cloud agent enters a downstream repo to work, it checks if templates/skills lag upstream and syncs them cleanly on entry (keeping the single-repo sync branch lock `chore/upstream-sync` to avoid multi-agent collisions, and never mixing unrelated library bumps into feature PRs).
   - **Piggyback on Next Immediate Cascade**: The next high-impact upstream cascade naturally carries all accumulated upstream commits in one pass.
   - **Accumulation Auto-Flush**: Once accumulated deferred commits hit **>= 5 commits** or **>= 14 days**, the current upstream merge automatically upgrades to an Immediate Full Cascade.

## 1. Dynamic Repository Discovery & Mandatory DAG Reconciliation Table

Whenever an upstream change lands on its default branch (template updates, shared library/subrepo API changes, or shared CI/tooling changes):
1. **Mandatory Pre-Cascade Topology Scan**: Before cascading any upstream merge, run the bundled zero-dependency cross-repo discovery script to generate the authoritative full-account **DAG Cascade Reconciliation Table**:

```bash
# Generate Markdown DAG reconciliation table (pass --check-migration <id> when an upstream migration ledger exists)
node .agents/skills/go/scripts/discover-dependents.mjs --upstream <owner/repo> --check-migration <id> --markdown

# Structured JSON output (for subagent wave scheduling)
node .agents/skills/go/scripts/discover-dependents.mjs --upstream <owner/repo> --json
```

2. **Automatic Exclusions & Adaptive Default Branch**:
   - Automatically scans all accessible non-archived, non-fork repositories (excluding `ci-worker*` proxies and optional ignore entries);
   - Dynamically reads each repository's real `default_branch` from GitHub API (e.g., `main`, `dev` — **never** hardcode `main`).
3. **Full-Spectrum Dependency Detection**:
   - Inspects `.pengj-templates/manifest.json` (`pengj-templates` consumers), `.pengj-templates/subrepo.toml` / `.gitmodules` (`submodule`), `.pengj-templates/migrations.toml` (all registered watermarks), `Cargo.toml` (`cargo-git`), and `packaging/` / `.github/workflows/release*.yml` (`release-pin`).
   - Sorts all impacted repositories in **topological order** (e.g., `pengj-templates` → shared libraries/frameworks → leaf application repos) and detects any mutual dependency cycles.

## 2. Cascading Update, Migration Consumption & Breaking Adaptation Rules

- **Mandatory Zero-Omission DAG Reconciliation Gate**: Every impacted active repository listed in the `discover-dependents.mjs` DAG Reconciliation Table MUST be upgraded, verified green, and merged to its default branch—or explicitly recorded in the reconciliation table with a concrete exemption reason—before the orchestrator may declare the run complete.
- **Upstream First, Zero Downstream Compat Debt**: Land and verify the upstream repository on its default branch first (with sharded `docs/migrations/YYYY-MM-DD-<slug>.md` entries for public API/new-system changes). Never add temporary compatibility shims in upstream just to delay downstream updates.
- **Interface-Ready Pipeline Pre-warm**: Once upstream core public interfaces/schemas stabilize on the integration branch (e.g. only independent UI tail tickets or final remote checks remain), Commander may pre-warm downstream isolated branches and read-only adaptation prep; as soon as upstream advances its default branch, bump submodule/dependencies immediately to eliminate pure cross-repo serial wait.
- **Mutual Dependency Cycle Breaking (Source vs. Release Binary)**: When a source dependency and a release-binary dependency form a directed cycle (e.g., Repo B depends on Repo A by source, while Repo A's packaging workflow pins Repo B's release binary), break the cycle strictly in topological order: upgrade and release the source consumer (Repo B) first, then bump Repo A's packaging pin with `[skip-migration: <reason>]` so packaging-only updates terminate the cascade without infinite loops.
- **Affected-Crate, Migration-Ledger & Pre-Dispatch Ancestor Filter (Delegated to `Integrator / Ops`, Zero Wasted Slots)**: Whenever an upstream migration ledger entry exists, Commander delegates **`Integrator / Ops`** to run `discover-dependents.mjs --check-migration <id>` and pre-dispatch ancestor filtering, then dispatches `Downstream Propagator` subagents **in parallel per topological wave ONLY** for `PENDING` repositories (skipping `ALREADY_ABSORBED` repos whose default-branch `.pengj-templates/migrations.toml` already records `<id>`). Before dispatching any remaining `Downstream Propagator`, (1) run a fast pre-dispatch ancestor check (`git merge-base --is-ancestor <target_sha> <downstream_pinned_sha>` or GitHub Compare API) and skip any repository whose default branch already includes `<target_sha>`, and (2) filter the remaining DAG by the upstream diff's affected crates and `docs/migrations/*.md` ledger entries—dispatch **only** to active repositories that actually consume an affected crate or match breaking symbols, and explicitly mark already-absorbed, already-current, or zero-impact transitive repositories as exempt in the reconciliation table without burning subagent slots.
- **One Bounded Subagent Per Downstream Repo & Tiered Downstream Propagation**:
  - For repositories at the same topological level, dispatch independent **Downstream Propagator subagents** in parallel (respecting single-runner limits when Dagu is used).
  - **Tiered Downstream Propagation Sizing**:
    - **Lightweight downstream repos** (submodule bump + minor adaptation): single `Downstream Propagator` subagent end-to-end.
    - **Heavy downstream repos** (estimated `git diff --stat` > 10 files or large multi-crate migration): split into a two-stage relay — **Implementer** (local edits + remote compile/test green) → **Verifier/Merger** (`devbox --run-id <ID> fmt-diff --workdir <repo>` + `rebase origin/<default_branch>` + final check + PR merge).
  - **Propagator / Verifier `fmt-diff` Directive**: Format fixes MUST run `devbox --run-id <ID> fmt-diff --workdir <repo>` (auto-fetches and applies locally; never hand-parse stdout with regex).
  - **Template Cascade (`pengj-templates` changed)**: Run `pengj-templates-cli update --sync-skills` (or equivalent sync), automatically resolve `needs_review` / `conflicted` items and breaking template changes, stage precisely (never `git add .`), and commit in the target repo's configured `commit_zh` language.
  - **Auto-Sync Downstream Forks on Upstream `pengjiaxusz/ci-worker` Merge**: Whenever new commits land on `pengjiaxusz/ci-worker` `main`, without waiting for user prompting, the Agent MUST immediately enumerate all downstream forks via `gh api repos/pengjiaxusz/ci-worker/forks --jq '.[].full_name'` and fast-forward sync every fork to upstream `main` via `gh api -X POST repos/<fork>/merge-upstream -f branch=main`.
  - **Library / Subrepo / Release-Pin Cascade**: Bump the submodule pointer, `Cargo.toml` git `rev`, or release version pin, invoke `dependency-migrate` (`migration-ledger.mjs pending` → adapt all `breaking`/`new-system`/`deprecation` entries → `mark-applied`) to consume the upstream `docs/migrations/*.md` ledger and advance `.pengj-templates/migrations.toml`, refactor all broken call sites cleanly (no compat wrappers), and remove obsolete local workarounds.

## 3. Verification Gates & Mandatory Default-Branch Merge

Every single repository—upstream or downstream—must pass the same hard gates and **must actually land on its default branch**:
1. **Independent Code Review**: Zero blockers or architectural hacks.
2. **Remote Verification Green (`verify-routing`)**:
   - PC Dagu configured (default) → Windows + same-machine WSL2 Linux green via Dagu (`dagu` skill), skipping slow cloud CI (trigger cloud CI once right before merge only when hard branch protection requires `ci/*`);
   - No Dagu configured (fallback) → public repo uses native GitHub Actions CI; private repo uses same-org `ci-worker` Commit Statuses (`ci/*`).
   - **Never force-merge on red checks.**
3. **Adaptive Default Branch, Mandatory Merge & Post-Merge Verification**:
   - Detect each repo's actual default branch via GitHub API (`main`, `dev`, etc.—never hardcode `main`).
   - Prefer linear merge strategies allowed by the repo (`rebase` or `squash`; fallback to `merge` only if required by repo settings).
   - **Never stop at "PR open" or "CI green"**: actively execute the merge API / `gh pr merge`, then **re-query the PR** to verify `merged == true` (default branch HEAD advanced) and confirm any linked primary issue is `CLOSED` (close explicitly if needed).
4. **Failure Isolation**:
   - If one downstream repo fails CI or adaptation, its subagent enters a bounded fix-and-relay loop without blocking unrelated downstream repos.
   - Only if a repo hits a hard GitHub branch-protection error requiring external human approval or exhausts retries may its PR remain open, and it must be surfaced clearly in the final summary.

## 4. Unidirectional Privacy Isolation

If a pain point originates in a **private** downstream application repo and requires changing a **public** upstream library or `pengj-templates`:
- Issues, PRs, commits, ADRs, and comments pushed to the **public** upstream repository must **never** leak private repo names, business logic, internal paths, or secrets.
- Land the generic upstream change first, then switch back to the private downstream repo to consume and adapt it.