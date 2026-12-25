# Decision & Evidence Protocol (Go Reference)

## 1. Evidence-First Mandate (No Research, No Opinion)

Never rely on intuition, memory, or "it probably works" for any engineering judgment:
- **Codebase facts**: Verify actual call sites, types, configs, and CI workflows via fresh read-only **`Scout / Researcher` subagents** (parallelized by module/dimension; Commander never reads source files directly).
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
- **Dissolve Conflicts & Zoom Out Beyond Single-Point Fixes**:
  - **Better third option over workarounds or amputations**: When two requirements collide during Grill or architecture review, do not settle for binary compromise, temporary bypasses, or stripping features (e.g., gating debug tools blindly on `debug_assertions`). First look one level up for a cleaner interaction or mechanism design that satisfies both sides without friction.
  - **Wide-angle scan with disciplined containment**: Never tunnel-vision on the single immediate symptom. Scan adjacent/hybrid scenarios, shared upstream debt worth fixing at the source, and full lifecycle phases (dev, headless automation, early debug builds, final release). Lock foundational contracts now and spin broader future themes out into tracked follow-up issues so they neither get lost nor bloat the current wave.
- **Underlying-First, Pit-of-Success & Explicit Escape Hatches (Caller Misuse = Underlying Design Flaw)**: Whenever fixing a bug, silent failure, or cross-layer conflict (e.g., framework defaults leaking into an app/game, silent no-op actions, missing audio), trace down to the underlying framework, engine, or shared abstraction first. Even when the immediate trigger is caller misuse, treat "easy to misuse or silently fail" as an underlying design defect—harden type/API contracts, fail-safe invariants, or explicit error reporting at the base layer (propagating downstream as needed) instead of leaving fragile callsite workarounds; keep upstream naming neutral without leaking downstream domain terms, and pair strict Pit-of-Success defaults with clear, explicit low-level escape hatches so advanced or hybrid callers are never locked out.
- **Explicit over Implicit & No Silent Fallback**: Require explicit declarations and mandatory parameters across API contracts, configs, and state transitions. Reject ambiguous magic defaults and silent fallbacks; when required inputs are missing or invalid, fail fast with explicit errors (or enforce at compile time via types) instead of guessing or silently recovering. Distinguish this from Pit-of-Success fail-safe invariants (e.g., disallowing unsafe behavior or preventing framework-default leaks by construction).
- **Zero Compatibility Layers (Non-Database)**:
  - Outside production databases or persistent user-data schemas, **do not** introduce backward-compatibility shims, deprecated aliases, or legacy fallback branches.
  - Break APIs/configs/templates cleanly, remove dead code immediately, and cascade updates to all accessible downstream repositories (see `cross-repo-topology.md`).
  - For wide mechanical refactors within a repo, use clean expand-contract slices or a single green integration branch—leaving zero legacy code at merge time.
- **Direct Fixing of Discovered Pre-Existing & Non-Target Issues (Never Report-Only)**:
  - **Hard Mandate**: Any pre-existing defect, baseline test failure, toolchain/IPC blocker, or upstream/subrepo issue uncovered during investigation, testing, review, or inspection **must be root-caused, fixed, verified green, and merged into its default branch**.
  - **Zero Excuses for Skipping**: It is strictly forbidden to report a discovered problem without fixing it under excuses such as *"pre-existing on `main`"*, *"unrelated to this change"*, or *"deferred to a follow-up ticket"*.
  1. **Simple / Local Issues**: The **active executing subagent (`Implementer` / `Fixer`)**—or a freshly dispatched `Fixer`—fixes them directly in-flight (in the current branch or a clean companion commit) and verifies green rather than deferring to backlog (Commander NEVER edits files directly).
  2. **Complex, Multi-Slice, or Upstream/Subrepo Issues**: Fold into the active Spec (or dispatch `Planner` to open a compliant upstream Spec + Ticket via `to-spec` → `to-tickets`, verified via `gh-issue-ops.mjs verify-issue` / `verify-spec`) and dispatch a fresh bounded subagent to root-cause, fix, verify green, merge into the default branch, and close as `Done`. When the root cause lives in an upstream/subrepo, follow strict one-way isolation (fix and merge the upstream repo without leaking downstream context, then sync the parent repo pointer).
  3. **Commander-Owned Audit Triage, Follow-up Suggestions & Autonomous ADR Re-Evaluation (3-Way Triage)**: Candidates produced by open-ended audits/optimizations (e.g., `improve-codebase-architecture`) as well as follow-up suggestions or non-defect improvements discovered in-flight are **Commander-owned by default, NOT a human-facing TODO**. Never dump routine improvements into Phase 4 and emit `【auto-finished】`, and never let the same discoverer subagent blindly implement every candidate it found. Dispatch a fresh-context **Evaluator subagent** (strictly isolated from the discoverer) to triage every candidate into one of three buckets (if every audit candidate is rejected, report the evaluation rationale cleanly in Phase 4 without forcing unnecessary code churn):
     - **Adopt & Execute Now (Before `【auto-finished】`)**: Valuable improvements of normal/moderate scale that do not overturn core product identity—implement, verify green, and merge into the default branch. If a candidate conflicts with an existing **ADR**, the Evaluator subagent autonomously assesses whether that ADR is outdated or worth superseding/amending (human involvement is **not** required for routine architectural ADR evolution); if warranted, supersede/update the ADR alongside the code change.
     - **Reject Cleanly**: Low-ROI or unnecessary suggestions—drop them without creating backlog noise.
     - **Truly Massive / Identity-Changing Only (Human-Facing)**: Reserve human-facing follow-up suggestions strictly for massive-scale initiatives that fundamentally alter the project's core positioning or foundational ADR boundaries (e.g., adding PBR or a full 3D engine into a UI framework whose ADR explicitly mandates staying lightweight without a 3D engine). Record only these as `spec` (`Backlog`) proposals via `gh-issue-ops.mjs create-issue` and surface them in Phase 4.
     - **Mandatory Phase 4 Audit Transparency**: Whenever Commander evaluates follow-up suggestions or ADRs, Phase 4 MUST concisely report: **(a) what was evaluated**, **(b) the verdict**, and **(c) what was actually changed (including any amended/superseded ADR)**.
- **Strict Dichotomy: Direct Fixing of Pre-Existing Issues (Stay in Phase 2) vs. Plan-Level Hard Rollback (`SPEC_INVALIDATED`, Return to Phase 1)**:
  - **Direct Fixing (Stays in Phase 2)**: Pre-existing `main` bugs, baseline red tests, toolchain/IPC blockers, or local refactors discovered along the way that do **not** overturn the active Spec's core design contract or parallel ticket boundaries -> fix simple ones directly in-flight, or fold complex ones into the active Spec/sub-tickets and continue Phase 2.
  - **Plan-Level Hard Rollback (`SPEC_INVALIDATED`, Returns to Phase 1)**: Triggered **only** when primary code evidence proves at least one of:
    1. Core Spec premises, external APIs, or type invariants are falsified by the actual codebase;
    2. Interface contracts or non-overlapping file boundaries across already-split tickets suffer structural breakage so parallel waves cannot merge under the original plan;
    3. Only changing architectural direction (or overturning a settled decision/ADR) avoids introducing duct-tape glue.
  - **Anti-Thrashing Guardrail (Persisted via `spec_invalidated_count` in External Checkpoint)**:
    - Reaching **2** cumulative `SPEC_INVALIDATED` rollbacks on a single Spec mandates dispatching a fresh `Prototyper` for a throwaway spike verification (or escalating to Tier C `wayfinder` to clear fog)—never thrash endlessly between Phase 1 and Phase 2.
    - If a **3rd** invalidation still occurs after empirical spike verification, isolate that single invalidated sub-item under Section 5's single-point hard blocker rule, continue merging all remaining safe changes, and record exact blocking evidence in the checkpoint—strictly upholding the bi-state sentinel rule (never emit a `HUMAN` stop sentinel).

## 5. Safety Guardrails & Anti-Early-Stop Discipline (Zero `HUMAN` Sentinel)

`go` must resolve engineering, QA, retry, and `S3` tradeoffs autonomously without stopping for routine human approval:
1. **Irreversible Persistent/Database Data Risk & Missing External Credentials/Billing**: Never execute unverified destructive production database drops or unauthorized external billing actions; isolate that single sub-item, continue merging all safe items, and record the exact prerequisite in the checkpoint.
2. **`S3` Aesthetic & Design Decisions**: Do **not** stop for human taste calls—settle autonomously from existing design tokens, ADRs, and accessibility/UX evidence.
3. **Convergence Retries**: If a subagent stalls on the same failure, trigger a fresh-context `handoff` with a new strategy rather than giving up; if step headroom is low, externalize the checkpoint and emit `【auto-resume: <step_fingerprint>】`.
4. **Zero `HUMAN` Sentinel & Zero Polite Early-Stop**: **Never** emit any uppercase English `HUMAN` stop marker, **never** omit the final bi-state sentinel, and **never** end a turn asking *"If you'd like me to proceed, I can start Wave N..."* while unmerged PRs or remaining defects exist.