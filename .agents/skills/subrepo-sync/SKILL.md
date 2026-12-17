---
name: subrepo-sync
description: >-

  Universal sub-repository / submodule synchronization, deterministic migration-ledger consumption, commit impact analysis, and adaptation workflow. After upgrading pointers, invokes dependency-migrate to consume upstream docs/migrations/*.md ledgers and advance .pengj-templates/migrations.toml watermarks, falling back to semantic Conventional Commits clustering when no ledger exists. Use when updating Git submodules, CMake FetchContent dependencies, embedded sub-repos, or syncing downstream repos with subrepo changes. Triggers: subrepo-sync, submodule-sync, subrepo, submodule, update-subrepo, upgrade-subrepo, sync-submodule.

---

<!-- PENGJ_TEMPLATE_START -->

# Sub-Repository Sync & Adaptation (Subrepo Sync)

Safely upgrade sub-repositories (Git submodules, CMake FetchContent targets, vendored repos), consume upstream structured migration ledgers (`docs/migrations/*.md`) via `dependency-migrate`, advance `.pengj-templates/migrations.toml` watermarks, refactor host code, and enforce project gates.

## Quick Start

Prefer the cross-platform migration ledger engine first whenever `.pengj-templates/migrations.toml` is present; fall back to the PowerShell commit-clustering helper only when an upstream has no migration ledger:

```bash
# 1. Inspect pending structured migration ledger entries (cross-platform, zero-dependency)
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs pending

# 2. Extract exact docs/migrations/*.md entries for a specific ref range
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs diff \
  --upstream <name> --from <old_ref> --to <new_ref>
```

```powershell
# Fallback for legacy upstreams without docs/migrations/: cluster commits via PowerShell
pwsh .agents/skills/subrepo-sync/scripts/show-unapplied-commits.ps1 -SubrepoPath "<path/to/subrepo>"
pwsh .agents/skills/subrepo-sync/scripts/show-unapplied-commits.ps1 -SubrepoPath "<path/to/subrepo>" -Update
```

## The Registry Is the Single Source of Truth

**Read `.pengj-templates/subrepo.toml` and `.pengj-templates/migrations.toml` first.** `.pengj-templates/subrepo.toml` is the machine-readable registry of every sub-repository this project depends on: one `[[subrepo]]` table per entry, carrying the name, the relative path, the dependency mode, the upstream tracking branch and whether the sub-repository ships its own workspace definition. `.pengj-templates/migrations.toml` tracks the migration watermark (`last_migrated_ref`, `applied_ids`, `dismissed_ids`) across `submodule`, `cargo-git`, and `release-pin` upstreams.

```toml
[[subrepo]]
name = "example-subrepo"
path = "submodules/example-subrepo"
mode = "submodule"        # submodule | fetch | local
upstream = "origin/main"
has_workspace = false
expose_skills = ["example-skill"]   # optional: bridged to root .agents/skills/ by `doctor --fix`
```

Two rules follow from it:

- **The registry decides which sub-repositories exist.** Do not work from a hand-maintained
  Markdown table: it cannot be parsed, so the skill and the health check would disagree about
  what the project depends on. The health check (`pengj-templates-cli subrepo check`) reads this
  very file, so the set of entries the skill suggests upgrading is the set the check verifies.
- **The dependency mode decides what to do.** `submodule` needs pointer and readiness checks;
  `fetch` is pinned by the host build system; `local` is a sibling directory on this machine.
  The mode is a closed enum — an unknown value is a hard error, never a silent skip.

List the registry in human-readable form with:

```powershell
pengj-templates-cli subrepo list --dir .
```

## Standard Upgrade Workflow

```
[0. Read registries] ──► [1. Baseline & Target] ──► [2. Checkout / Pointer Update] ──► [3. Migration Ledger (dependency-migrate) / Fallback Clustering] ──► [4. Host Refactor & Watermark Advance] ──► [5. Gate Verification & Commit]
```

### Step 0: 0-API Freshness Short-Circuit (Mandatory at Start & Before Opening a PR)
Before syncing, building, or opening a PR, run a deterministic **0-API freshness check** against the host default branch so concurrent cascades never waste builds or open superseded PRs:

```bash
git fetch origin <default_branch>
ORIGIN_SUBMOD_SHA=$(git rev-parse "origin/<default_branch>:<subrepo-path>")
if git -C <subrepo-path> merge-base --is-ancestor <target_sha> "$ORIGIN_SUBMOD_SHA"; then
  echo "Already included/superseded by origin/<default_branch> ($ORIGIN_SUBMOD_SHA); stop immediately."
  exit 0
fi
```

If `<target_sha>` is already an ancestor of `<origin_default_submod_sha>`, **stop immediately** and report that the target commit is already superseded/included on `<default_branch>`. Re-run this exact 0-API check right before pushing or opening a PR.

### Step 1: Baseline & Target Discovery
1. Read current baseline commit: `git -C <subrepo-path> rev-parse HEAD`.
2. Discover target commit source:
   - Sibling local dev worktree (`..\<name>`);
   - Environment variable `$env:<NAME>_DIR`;
   - Remote upstream branch (`origin/main` or `origin/master`).
3. **When several pending commits each bumped the pin, settle the ordering before picking a target**:
   the new pin must be a **descendant** of the old one, otherwise the features you merge in
   **silently fail** (surfacing as missing properties or symbols at the API/QML layer).
   Read each commit's pin (`git show <sha>:<lockfile> | grep <PIN variable>`), run
   `git fetch origin <sha>` inside the subrepo first (the object is usually absent locally —
   **the fetch is mandatory**), then check `git merge-base --is-ancestor <old> <new>`;
   finally confirm the target capability really exists in the source tree actually used for builds.

### Step 2: Safe Checkout & Pointer Update
- Verify host and subrepo working trees are clean (`git status --short`).
- Checkout target commit in the subrepo (`git checkout <target-hash>` or `git submodule update`).

### Step 3: Deterministic Migration Ledger Consumption (Primary) & Commit Clustering (Fallback)
1. **Primary (`dependency-migrate`)**: Whenever `.pengj-templates/migrations.toml` registers this upstream (or the upstream maintains `docs/migrations/`), immediately run `node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs pending` (or `diff --upstream <name> --from <old> --to <new>`) and follow the `dependency-migrate` skill to execute every pending `breaking`, `new-system`, and `deprecation` entry in chronological order.
2. **Fallback (Semantic Commit Clustering)**: Only for upstreams without `docs/migrations/` entries, extract commits via `git log <old>..<new> --oneline --no-merges` and cluster:
   - **💥 Breaking Changes**: `feat!:`, `fix!:`, `BREAKING CHANGE:` ➔ Check signature & breaking API changes.
   - **🎬 Motion & Transitions**: `motion`, `easing`, `animate` ➔ Verify exit transitions, easing curves, and duration collapse.
   - **🎨 Tokens & Themes**: `token`, `theme`, `palette`, `color` ➔ Ensure foreground/background color coherence.
   - **📐 Styles & Layers**: `styles`, `cascade-layer`, `layer`, `css` ➔ Ensure cascade layer order is preserved.
   - **🧩 Canonical Components**: `component`, `feat(...)` ➔ Replace host handwritten wheels with upstream components.
   - **⚡ Performance & 🐛 Fixes**: `perf:`, `fix:` ➔ Clean up temporary workarounds in the host.

### Step 4: Host Refactoring, Adaptation & Watermark Advancement
1. Replace duplicate host implementations with canonical components and apply all `dependency-migrate` adaptations.
2. Comply with project architecture red lines (declared in the project-specific area below).
3. After adaptation and verification pass, atomically advance `.pengj-templates/migrations.toml` via:

```bash
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs mark-applied \
  --upstream <name> --ref <new_ref> --apply <id1,id2> [--dismiss <id3>]
```

Then confirm zero remaining drift with `node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs pending --fail-on-pending`.

### ⚠️ Rebuild the Test Target First (Stale Artifact Trap)

A normal build usually **produces only the main executable, not the test executables**; the dependency's
modules (static libraries, resources, QML) are compiled into each test executable. If you run test gates
right after bumping the dependency pin, **the old executables load the new source tree's resources with
the old dependency modules**, producing a string of errors that look self-inflicted:

- `Cannot assign to non-existent property "<newly added property>"`;
- `Type <host component> unavailable`;
- If host code was changed in parallel, unrelated errors of the same shape appear too
  (same cause: the executable predates that property).

**These are stale-artifact false positives, not regressions** — rebuild/relink the test target and they
disappear. Before investigating, confirm the test executables were built *after* the dependency update.

### Step 5: Verification Gates & Conventional Commit
1. Run host compilation, static checks, and unit tests.
2. If the entry declares `expose_skills`, run `just doctor --fix` to refresh or self-heal projected links under `.agents/skills/`.
3. Run project hygiene, migration watermark check (`pengj-templates-cli migration check` / `gate check-migration`), and UI verification gates.
4. **Pre-Push Submodule Pointer & Freshness Check**: Right before committing/pushing a downstream integration PR, run `git fetch origin <default_branch>` and check both (a) Step 0's 0-API freshness short-circuit (`git merge-base --is-ancestor <target_sha> <origin_default_submod_sha>` — stop cleanly if already superseded/included), and (b) whether `origin/<default_branch>:<subrepo-path>` is already ahead of your local base submodule pointer (`git rev-parse <base_ref>:<subrepo-path>`). If `origin/<default_branch>`'s submodule pointer has advanced ahead of your local base, rebase and align your branch onto `origin/<default_branch>` first before committing and pushing to avoid merge-window rebases. Once aligned, commit host changes (including updated `.pengj-templates/migrations.toml`) using Conventional Commits: `chore(deps): update <subrepo> to <short-hash> and adapt <changes>`.

## Progressive Disclosure & Reference

- [Detailed Architecture & Integration Modes](REFERENCE.md)
- [Real-World Upgrade & Refactoring Examples](EXAMPLES.md)

<!-- PENGJ_TEMPLATE_END -->

<!-- Project-specific section below: template updates only replace the managed block above; this section belongs to the project and is preserved in full. -->
## Project-Specific Subrepo Configuration & Gate Contracts

> Declare this project's subrepo paths, domain clustering keywords, host verification gates, and architectural boundaries here.

### 1. Managed Subrepo Registry
| Subrepo Name | Relative Path | Dependency Mode (Submodule / FetchContent / Local) | Upstream Tracking Branch |
| :--- | :--- | :--- | :--- |
| `example-subrepo` | `submodules/example-subrepo` | Git Submodule | `origin/main` |

### 2. Host Architectural Boundaries
- **Single source of truth**: Never modify or fork inside dependency cache directories; all shared components and contracts must come from upstream.
- **Component self-bootstrapping**: Once upstream ships a canonical component, refactor and remove any duplicate host-side hand-written implementation.

### 3. Project-Specific Verification Gates
```powershell
# Static and build checks
# cargo check --workspace
# pnpm build

# Automated tests and hygiene gates
# cargo test --workspace
# pwsh tools/hygiene.ps1
```