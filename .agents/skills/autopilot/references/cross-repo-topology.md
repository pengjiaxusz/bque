# Federated Cross-Repo Topology & Cascading Merge (Autopilot Reference)

Treat all accessible repositories across the user's personal account and organizations as **one unified engineering ecosystem**.

## 1. Dynamic Repository Discovery (Zero Manual Registry)

Whenever an upstream change lands on its default branch (template updates, shared library/subrepo API changes, or shared CI/tooling changes):
1. Enumerate all accessible repositories via GitHub API across the authenticated user and every accessible organization (`GET /user/repos?affiliation=owner,organization_member&per_page=100`, paginating to completion).
2. **Automatic Exclusions**:
   - Skip `archived == true` repositories;
   - Skip `fork == true` repositories and `ci-worker*` proxy repositories;
   - Skip any repository explicitly listed in an optional user/repo ignore list.
3. **Build Live Dependency Topology**:
   - Inspect each candidate repo's default branch metadata (lightweight API/contents checks):
     - `.pengj-templates/manifest.json` → depends on `pengj-templates`;
     - `.pengj-templates/subrepo.toml` / `.gitmodules` → depends on listed subrepos;
     - `Cargo.toml` / `package.json` / build manifests → depends on matching accessible git/path upstream repos.
   - Sort impacted repositories in **topological order** (e.g., `pengj-templates` → shared libraries/frameworks → leaf application repos).

## 2. Cascading Update & Breaking Adaptation Rules

- **Upstream First, Zero Downstream Compat Debt**: Land and verify the upstream repository on its default branch first. Never add temporary compatibility shims in upstream just to delay downstream updates.
- **One Bounded Subagent Per Downstream Repo**:
  - For repositories at the same topological level, dispatch independent **Downstream Propagator subagents** in parallel (respecting single-runner limits when Dagu is used).
  - **Template Cascade (`pengj-templates` changed)**: Run `pengj-templates-cli update --sync-skills` (or equivalent sync), automatically resolve `needs_review` / `conflicted` items and breaking template changes, stage precisely (never `git add .`), and commit in the target repo's configured `commit_zh` language.
  - **Library / Subrepo Cascade**: Bump the submodule pointer / git rev / version pin (following `subrepo-sync` conventions), refactor all broken call sites to the new upstream API cleanly (no compat wrappers), and remove obsolete local workarounds.

## 3. Verification Gates & Adaptive Auto-Merge

Every single repository—upstream or downstream—must pass the same hard gates before merging:
1. **Independent Code Review**: Zero blockers or architectural hacks.
2. **Remote CI Green (`verify-routing`)**:
   - Public repo → native GitHub Actions CI green;
   - Private repo → same-org `ci-worker` Commit Statuses (`ci/*`) all green;
   - Hardware-specific checks (GPU/Vulkan/Win11/Benchmark) → Dagu verified when configured.
   - **Never force-merge on red checks.**
3. **Adaptive Default Branch & Merge Strategy**:
   - Detect each repo's actual default branch via GitHub API (`main`, `dev`, etc.—never hardcode `main`).
   - Prefer linear merge strategies allowed by the repo (`rebase` or `squash`; fallback to `merge` only if required by repo settings).
4. **Failure Isolation**:
   - If one downstream repo fails CI or adaptation, its subagent enters a bounded fix-and-relay loop without blocking unrelated downstream repos.
   - If a repo hits hard branch protection requiring manual human approval or exhausts retries, leave its PR open cleanly and surface it in the final delivery report.

## 4. Unidirectional Privacy Isolation

If a pain point originates in a **private** downstream application repo and requires changing a **public** upstream library or `pengj-templates`:
- Issues, PRs, commits, ADRs, and comments pushed to the **public** upstream repository must **never** leak private repo names, business logic, internal paths, or secrets.
- Land the generic upstream change first, then switch back to the private downstream repo to consume and adapt it.
