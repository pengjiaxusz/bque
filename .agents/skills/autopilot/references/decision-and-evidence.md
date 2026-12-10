# Decision & Evidence Protocol (Autopilot Reference)

## 1. Evidence-First Mandate (No Research, No Opinion)

Never rely on intuition, memory, or "it probably works" for any engineering judgment:
- **Codebase facts**: Verify actual call sites, types, configs, and CI workflows by reading the files before proposing changes.
- **External facts**: Consult primary documentation, specs, or upstream source code via a fresh **Researcher subagent** (following `research` conventions).
- **Comparative tradeoffs**: Whenever ≥2 viable designs compete on performance, memory footprint, compile time, API ergonomics, or edge-case behavior, **do not pick by gut feel**—run an executable prototype or benchmark first.

## 2. Adversarial Dual-Agent Grill, Single-Pipeline Issue Discipline & Script Gates

1. **Adversarial Dual-Agent Grill (`Griller Subagent ↔ Commander`)**:
   - In Tier B / C / Q—and whenever a design or QA fix plan has unresolved tradeoffs—spawn a fresh-context **Griller subagent** (passing `grilling/SKILL.md` or `grill-with-docs/SKILL.md` path + pointers) rather than self-approving in one context.
   - Griller acts as a skeptical Staff Engineer and sends **3–5 sharpest unresolved decisions per round** (with code evidence + recommended option); Commander answers decisively from global context, Research/Prototype evidence, and ADR/GLOSSARY constraints via `send_message` to the same Griller.
   - Converge within **2–3 rounds** to `GRILL_CONVERGED` and emit a structured **Grill Decision Record**, then pass it by pointer to a **fresh-context `Planner` subagent** (never reuse `Griller`'s slot).
2. **Single-Pipeline Issue Creation Iron Rule & Hard Script Gates**:
   - Outside trivial one-line typos, **all** requirements and QA defects MUST pass through `to-spec` → `to-tickets` → `implement-spec`, authored by a fresh-context **`Planner` subagent** after a single-batch **Reverse Check-in** to Commander—never author Specs/Tickets in main context and never scatter bare `bug` / `feat` issues per QA batch.
   - During sharded QA sweeps, create exactly **1** `Backlog` draft `spec` Issue on the first defect using `gh-issue-ops.mjs create-issue --draft`, append all subsequent batch findings in place (checking with `verify-issue --draft`), finalize via Adversarial Grill + `Planner`, and pass `verify-spec` without `--draft`.
   - **Local Preflight & Body Structure Gates (`gh-issue-ops.mjs`)**:
     - `create-issue` runs zero-network local fail-fast preflight validation before calling GitHub APIs (`--draft` exempts unfinalized QA draft specs from the 7-section check; `--sub-ticket` enforces `[i/N]` + `## Parent`; omitting `--status` skips status/assignee checks).
     - `verify-issue` and `verify-spec` hard-enforce the 7-section Spec body + ≥1 numbered user story (unless `--draft`), Ticket body sections (`## What to build`, `## Acceptance criteria`, ≥1 `- [ ]` or `- [x]` item), and narrow-regex hard rejection of concrete source file paths (excluding URLs, `gh-issue-ops.mjs` invocations, fenced code blocks, and `## Further Notes` / `## Original Idea`).
     - `verify-spec` additionally enforces `subs.length > 0` whenever parent Spec status is not `Backlog`, plus `[i/N]` index, `## Parent`, and denominator `N == subs.length` across every sub-ticket.

## 3. Autonomous Prototype & Benchmark Rules

1. **Trigger**: Mandatory whenever a decision hinges on unverified runtime/performance/behavioral tradeoffs.
2. **Environment Routing (`verify-routing`)**:
   - In a **No-Build Environment** (RAM ≤ 4 GiB or avail < 3 GiB), **never** compile or benchmark locally—run the benchmark on a configured high-performance PC Dagu node first (Windows + WSL2 Linux, skipping slow cloud CI), falling back to remote CI when no Dagu node is available.
3. **Isolation & Cleanup**:
   - Keep throwaway spike/benchmark code in a scratch directory or an unmerged `prototype/<slug>` branch; **never** merge prototype scaffolding into the default branch.
   - Record the quantitative results (numbers, environment, winning option, rejected options) directly inside the Spec, ADR, or resolution comment as permanent evidence.

## 4. Long-Term Optimal Architecture, Zero-Compat Policy & Direct Fixing of Pre-Existing Issues

- **Ignore Code Volume as an Excuse**: Agents produce and refactor code rapidly. Choose the cleanest long-term architecture even if it touches many files or requires rewriting a subsystem.
- **Architecture Health Gate (Fix Rot On Contact)**: During both design and independent `code-review`, explicitly test: *"Does this change leave behind special cases, duct tape, or awkward abstractions?"* If yes, expand the plan to refactor the root cause cleanly instead of patching around it.
- **Zero Compatibility Layers (Non-Database)**:
  - Outside production databases or persistent user-data schemas, **do not** introduce backward-compatibility shims, deprecated aliases, or legacy fallback branches.
  - Break APIs/configs/templates cleanly, remove dead code immediately, and cascade updates to all accessible downstream repositories (see `cross-repo-topology.md`).
  - For wide mechanical refactors within a repo, use clean expand-contract slices or a single green integration branch—leaving zero legacy code at merge time.
- **Direct Fixing of Discovered Pre-Existing & Non-Target Issues (Never Report-Only)**:
  - **Hard Mandate**: Any pre-existing defect, baseline test failure, toolchain/IPC blocker, or upstream/subrepo issue uncovered during investigation, testing, review, or inspection **must be root-caused, fixed, verified green, and merged into its default branch**.
  - **Zero Excuses for Skipping**: It is strictly forbidden to report a discovered problem without fixing it under excuses such as *"pre-existing on `main`"*, *"unrelated to this change"*, or *"deferred to a follow-up ticket"*.
  1. **Simple / Local Issues**: Fix them directly in-flight (in the current branch or a clean companion commit) and verify green rather than deferring to backlog.
  2. **Complex, Multi-Slice, or Upstream/Subrepo Issues**: Fold into the active Spec (or dispatch `Planner` to open a compliant upstream Spec + Ticket via `to-spec` → `to-tickets`, verified via `gh-issue-ops.mjs verify-issue` / `verify-spec`) and dispatch a fresh bounded subagent to root-cause, fix, verify green, merge into the default branch, and close as `Done`. When the root cause lives in an upstream/subrepo, follow strict one-way isolation (fix and merge the upstream repo without leaking downstream context, then sync the parent repo pointer).
  3. **Only Allowed Pause & Non-Defect Vision Proposals**: Pause and escalate **only** if fixing the issue triggers a hard circuit breaker. Only non-defect long-term architectural vision improvements may be recorded as proposal issues (`spec(<scope>): <concise title>`, label `spec`, status `Backlog`, created via `gh-issue-ops.mjs create-issue` and verified via `verify-issue`, using `--draft` only if still an unfinalized idea draft) and surfaced in Phase 4.

## 5. Hard Circuit-Breaker Boundaries (Only Allowed Pauses)

`autopilot` must resolve 99% of decisions and discovered defects autonomously. Pause and ask the user **only** when one of these hard circuit breakers triggers:
1. **Irreversible Persistent/Database Data Risk**: Dropping production tables/columns, destructive schema migrations without verified data preservation, or irreversible deletion of persistent user data.
2. **External Billing, Credentials, or Account Permissions**: Paid services, missing tokens/secrets, OAuth consent, or org-level repository permissions the current token lacks.
3. **Pure Subjective `S3` Aesthetic Decisions**: Unconstrained visual taste calls (e.g., artistic palette/branding preference with no objective UX/accessibility criterion) that cannot be settled from existing design tokens or ADRs.
4. **Explicit User Stop Order**: The user explicitly instructs stopping or pausing execution.
5. **Unrecoverable Convergence Loop**: After exhausting bounded retries and fresh-context handoff relays (e.g., ≥2 full relay cycles / 6 failed attempts on the same blocker), the root cause still cannot be resolved autonomously.

When a circuit breaker triggers, stop immediately and report: (a) what was already completed/merged, (b) the exact blocker and evidence collected, and (c) 1–2 concrete recommended resolutions for the user to approve.