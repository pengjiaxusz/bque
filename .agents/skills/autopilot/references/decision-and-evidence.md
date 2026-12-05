# Decision & Evidence Protocol (Autopilot Reference)

## 1. Evidence-First Mandate (No Research, No Opinion)

Never rely on intuition, memory, or "it probably works" for any engineering judgment:
- **Codebase facts**: Verify actual call sites, types, configs, and CI workflows by reading the files before proposing changes.
- **External facts**: Consult primary documentation, specs, or upstream source code via a fresh **Researcher subagent** (following `research` conventions).
- **Comparative tradeoffs**: Whenever ≥2 viable designs compete on performance, memory footprint, compile time, API ergonomics, or edge-case behavior, **do not pick by gut feel**—run an executable prototype or benchmark first.

## 2. Autonomous Prototype & Benchmark Rules

1. **Trigger**: Mandatory whenever a decision hinges on unverified runtime/performance/behavioral tradeoffs.
2. **Environment Routing (`verify-routing`)**:
   - In a **No-Build Environment** (RAM ≤ 4 GiB or avail < 3 GiB), **never** compile or benchmark locally—run the benchmark on a configured high-performance PC Dagu node first (Windows + WSL2 Linux, skipping slow cloud CI), falling back to remote CI when no Dagu node is available.
3. **Isolation & Cleanup**:
   - Keep throwaway spike/benchmark code in a scratch directory or an unmerged `prototype/<slug>` branch; **never** merge prototype scaffolding into the default branch.
   - Record the quantitative results (numbers, environment, winning option, rejected options) directly inside the Spec, ADR, or resolution comment as permanent evidence.

## 3. Long-Term Optimal Architecture, Zero-Compat Policy & Side-Issue Triage

- **Ignore Code Volume as an Excuse**: Agents produce and refactor code rapidly. Choose the cleanest long-term architecture even if it touches many files or requires rewriting a subsystem.
- **Architecture Health Gate (Fix Rot On Contact)**: During both design and independent `code-review`, explicitly test: *"Does this change leave behind special cases, duct tape, or awkward abstractions?"* If yes, expand the plan to refactor the root cause cleanly instead of patching around it.
- **Zero Compatibility Layers (Non-Database)**:
  - Outside production databases or persistent user-data schemas, **do not** introduce backward-compatibility shims, deprecated aliases, or legacy fallback branches.
  - Break APIs/configs/templates cleanly, remove dead code immediately, and cascade updates to all accessible downstream repositories (see `cross-repo-topology.md`).
  - For wide mechanical refactors within a repo, use clean expand-contract slices or a single green integration branch—leaving zero legacy code at merge time.
- **Opportunistic Side-Issue Triage (Non-Target Problems Discovered Mid-Run)**:
  1. **Simple / Low-Risk Issues**: Fix them directly in-flight (in the current branch or a clean companion commit) rather than deferring to backlog.
  2. **Complex but Bounded Issues**: Open a compliant child/follow-up issue (`<type>(<scope>): <concise title>`, label `ticket:<type>`, verified via `gh-issue-ops.mjs verify-issue`) and dispatch a fresh bounded subagent to fix, verify, merge into the default branch, and close as `Done`—do not leave it rotting in backlog.
  3. **Extremely Complex Issues or Major Architectural Improvements**: If you uncover an extremely complex systemic problem or a significantly better major architectural direction that should not hijack the current delivery, record a compliant proposal issue (`spec(<scope>): <concise title>`, label `spec`, status `Backlog`, verified via `gh-issue-ops.mjs verify-issue`) and **explicitly surface it in the Phase 4 final summary** so the user sees the recommendation immediately.

## 4. Hard Circuit-Breaker Boundaries (Only Allowed Pauses)

`autopilot` must resolve 99% of decisions autonomously. Pause and ask the user **only** when one of these three hard circuit breakers triggers:
1. **Irreversible Persistent/Database Data Risk**: Dropping production tables/columns, destructive schema migrations without verified data preservation, or irreversible deletion of persistent user data.
2. **External Billing, Credentials, or Account Permissions**: Paid services, missing tokens/secrets, OAuth consent, or org-level repository permissions the current token lacks.
3. **Unrecoverable Convergence Loop**: After exhausting bounded retries and fresh-context handoff relays (e.g., ≥2 full relay cycles / 6 failed attempts on the same blocker), the root cause still cannot be resolved autonomously.

When a circuit breaker triggers, stop immediately and report: (a) what was already completed/merged, (b) the exact blocker and evidence collected, and (c) 1–2 concrete recommended resolutions for the user to approve.