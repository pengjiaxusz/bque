---
name: subrepo-sync
description: >-

  Universal sub-repository / submodule synchronization, commit impact analysis, and adaptation workflow. Extract unapplied commits between baseline and target, cluster changes by semantic Conventional Commits and domain subsystems (motion, tokens, styles, components, breaking changes), safe checkout/update, guide host refactoring and replacement of handwritten wheels, and enforce host verification gates. Use when updating Git submodules, CMake FetchContent dependencies, embedded sub-repos, or syncing downstream repos with subrepo changes. Triggers: subrepo-sync, submodule-sync, subrepo, submodule, update-subrepo, upgrade-subrepo, sync-submodule.

---

<!-- PENGJ_TEMPLATE_START -->

# Sub-Repository Sync & Adaptation (Subrepo Sync)

Safely upgrade sub-repositories (Git submodules, CMake FetchContent targets, vendored repos), extract unapplied commit history, cluster impact across subsystems, refactor host code, and enforce project gates.

## Quick Start

Run the built-in detection script from repo root to inspect differences or update:

```powershell
# 1. Inspect unapplied commits and analyze impact clustering
pwsh .agents/skills/subrepo-sync/scripts/show-unapplied-commits.ps1 -SubrepoPath "<path/to/subrepo>"

# 2. Confirm and check out target commits directly
pwsh .agents/skills/subrepo-sync/scripts/show-unapplied-commits.ps1 -SubrepoPath "<path/to/subrepo>" -Update
```

## The Registry Is the Single Source of Truth

**Read `.pengj-templates/subrepo.toml` first.** It is the machine-readable registry of every
sub-repository this project depends on: one `[[subrepo]]` table per entry, carrying the name,
the relative path, the dependency mode, the upstream tracking branch and whether the
sub-repository ships its own workspace definition.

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
[0. Read the registry] ──► [1. Baseline & Target] ──► [2. Unapplied Commits & Clustering] ──► [3. Safe Checkout / Update] ──► [4. Host Refactor & Adapt] ──► [5. Gate Verification & Commit]
```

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

### Step 2: Unapplied Commits & Semantic Impact Clustering
Extract commits via `git log <old>..<new> --oneline --no-merges` and cluster:
- **💥 Breaking Changes**: `feat!:`, `fix!:`, `BREAKING CHANGE:` ➔ Check signature & breaking API changes.
- **🎬 Motion & Transitions**: `motion`, `easing`, `animate` ➔ Verify exit transitions, easing curves, and duration collapse.
- **🎨 Tokens & Themes**: `token`, `theme`, `palette`, `color` ➔ Ensure foreground/background color coherence.
- **📐 Styles & Layers**: `styles`, `cascade-layer`, `layer`, `css` ➔ Ensure cascade layer order is preserved.
- **🧩 Canonical Components**: `component`, `feat(...)` ➔ Replace host handwritten wheels with upstream components.
- **⚡ Performance & 🐛 Fixes**: `perf:`, `fix:` ➔ Clean up temporary workarounds in the host.

### Step 3: Safe Checkout & Pointer Update
- Verify host and subrepo working trees are clean (`git status --short`).
- Checkout target commit in the subrepo (`git checkout <target-hash>` or `git submodule update`).

### Step 4: Host Refactoring & Adaptation
1. Replace duplicate host implementations with canonical components.
2. Comply with project architecture red lines (declared in the project-specific area below).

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
3. Run project hygiene and UI verification gates.
4. Commit host changes using Conventional Commits: `chore(deps): update <subrepo> to <short-hash> and adapt <changes>`.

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