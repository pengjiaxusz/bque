# Federated Cross-Repo Topology & Cascading Merge (Autopilot Reference)

Treat all accessible repositories across the user's personal account and organizations as **one unified engineering ecosystem**.

## 1. Dynamic Repository Discovery (Zero Manual Registry)

Whenever an upstream change lands on its default branch (template updates, shared library/subrepo API changes, or shared CI/tooling changes):
1. Enumerate accessible repositories with minimal REST quota: if a local/private hub registry (such as a private hub `config/repos.yaml`) or cached GraphQL repository list is available, read it first; otherwise query via GraphQL (separate 5,000 pts/h bucket) or paginate `GET /user/repos?affiliation=owner,organization_member&per_page=100` once per session.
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
- **Interface-Ready Pipeline Pre-warm**: Once upstream core public interfaces/schemas stabilize on the integration branch (e.g. only independent UI tail tickets or final remote checks remain), Commander may pre-warm downstream isolated branches and read-only adaptation prep; as soon as upstream advances its default branch, bump submodule/dependencies immediately to eliminate pure cross-repo serial wait.
- **One Bounded Subagent Per Downstream Repo**:
  - For repositories at the same topological level, dispatch independent **Downstream Propagator subagents** in parallel (respecting single-runner limits when Dagu is used).
  - **Template Cascade (`pengj-templates` changed)**: Run `pengj-templates-cli update --sync-skills` (or equivalent sync), automatically resolve `needs_review` / `conflicted` items and breaking template changes, stage precisely (never `git add .`), and commit in the target repo's configured `commit_zh` language.
  - **Auto-Sync Downstream Forks on Upstream `pengjiaxusz/ci-worker` Merge**: Whenever new commits land on `pengjiaxusz/ci-worker` `main`, without waiting for user prompting, the Agent MUST immediately enumerate all downstream forks via `gh api repos/pengjiaxusz/ci-worker/forks --jq '.[].full_name'` and fast-forward sync every fork to upstream `main` via `gh api -X POST repos/<fork>/merge-upstream -f branch=main`.
  - **Library / Subrepo Cascade**: Bump the submodule pointer / git rev / version pin (following `subrepo-sync` conventions), refactor all broken call sites to the new upstream API cleanly (no compat wrappers), and remove obsolete local workarounds.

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