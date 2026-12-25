---
name: skill-evolver
description: >-
  Dedicated fresh-context subagent / async bus-relay skill for upstream-first engineering & UI skill self-iteration: distills human critiques, S0/S1 regressions, or recurring QA/review/tooling failures into first-principles rules or static lint gates, updates the upstream single source of truth (template repo, static gate, or upstream framework repo—never patching downstream .agents/skills/ directly), enforces lazy triggering and anti-bloat deduplication, hot-syncs back into the active downstream workspace, and returns a <= 5-line receipt.
  Triggers: /skill-evolver, skill-evolver, ui-skill-evolver, evolve skill, distill lesson, self-iterate skill.
---

<!-- PENGJ_TEMPLATE_START -->
# Skill Evolver — Unified Upstream Self-Iteration Subagent

Turns recurring engineering failures, gate escapes, and human critiques (both general engineering and UI/UX) into permanent, first-principles upgrades in the **upstream single source of truth**—without polluting the main working agent's context or blocking active `/goal` / `/go` pipelines.

## 1. Isolation & Invocation Contract

- **Always a Dedicated Fresh Context (Zero Main-Loop Blocking)**: Never run upstream skill editing, template syncing, or cross-repo git operations inside the main feature/refactor/goal agent. Dispatch either a fresh `Local Subagent` (under `/go`) or fire-and-forget via `bus relay --weight small` (under `/goal`), passing only a **<= 10-line Lesson Payload**:
  ```markdown
  - Domain: <gate_tooling | workflow | ui_design | framework>
  - Source: <human_critique | independent_judge | ux_critic | parity_qa | code_review | ci_failure>
  - Severity & Recurrence: <S0/S1/S2> | <first_seen | recurring_N_times>
  - Phenomenon: <1-2 sentences describing the defect, escape, or repeated friction>
  - Evidence Pointer: <Issue/PR URL, CI run, or screenshot path>
  - Active Downstream Workspace: <path + current branch (optional if async)>
  ```
- **Ultra-Short Return Receipt**: Retire immediately after returning **<= 5 lines**:
  - Updated upstream repo & commit/PR
  - Distilled static gate or skill rule added/merged
  - Hot-sync status for active downstream workspace (`SYNCED` | `SKIPPED`)

## 2. Lazy Trigger & Confidence Gate (Prevent Token Waste & Upstream Pollution)

Clean, one-shot green runs incur **0 evolution tokens**. Before touching any upstream repo, pass the confidence gate:
- **Direct Human Critique (`human_critique`)**: Highest confidence—admit directly to first-principles distillation.
- **Automated Signals (`independent_judge`, `ux_critic`, `parity_qa`, `code_review`, `ci_failure`)**: Admit **only** when severity is **`S0/S1`** OR the same root cause recurred **`>= 2` times** across pages, rounds, or retries. One-off minor glitches belong in the local repo Issue only—never pollute upstream templates.

## 3. First-Principles Distillation (Three Steps)

### Step 1 — Abstract Phenomenon to First Principles
- **Hard Ban on Project-Specific Hacks**: Never encode single-page or single-repo special cases into general skills (e.g., "don't put button X on the bottom right of page Y").
- Ask *why* the failure escaped (missing invariant, blind spot in verification, broken symmetry, or missing feedback loop) and anchor concisely to established authorities when applicable (e.g., Ousterhout for module depth; Kent Beck for TDD; Don Norman, Alan Cooper, Nielsen, BJ Fogg, *Refactoring UI* for UI appearance & behavior).

### Step 2 — Route to the Exact Upstream Single Source of Truth
**Never edit downstream `.agents/skills/` in place** (they are template projections overwritten on the next sync). Follow the strict artifact priority pyramid—**(1) Underlying framework/engine Pit-of-Success defaults & API hardening (eliminate the bug class at the root, including when caller misuse exposed an easy-to-misuse API) > (2) Static gate / zero-token runtime invariant or sensory probe (auto-catch without LLM cost) > (3) Concise skill prose**—and route strictly by category:

| Rule Category | Upstream Single Source of Truth | Preferred Artifact |
| :--- | :--- | :--- |
| Underlying defaults, easy-to-misuse APIs, or cross-layer leaks (e.g., silent failures, framework defaults colliding with game/app windows) | Upstream UI/engine framework repo or shared runtime crate | **Pit-of-Success default/API hardening first** (make wrong usage unrepresentable or fail loudly) |
| Mechanically checkable static or runtime invariants (lints, hardcoded colors, audio/input/window sensory probes, commit/lang/lockfile rules) | Template static gate (`crates/gate`) / CI lint / framework runtime invariant probe | **Static gate or 0-token runtime probe first** (shrink prose to a 1-line pointer) |
| General engineering workflow, review, QA, verification, or multi-agent blind spots | Top-level template repo (`AGENTS.md`, `go`, `goal`, `code-review`, `qa-accept`, `verify-routing`) or `agent-bus` | Tighten gate / checklist item |
| Cross-framework UI visual/interaction principles or antipatterns | Top-level template repo (`ui-design` L0: `14-antipatterns.md`, `13-audit-rubric.md`, or matching shard) | Concise principle + good/bad contrast |
| Framework-specific widget selection, density, overlay, or API constraints | Framework template layer (e.g., `unbound-ui-design`) or upstream UI/engine repo | Matching framework reference shard |

### Step 3 — Deduplicate, Prevent Bloat & Verify Against the Failure
1. **Read Before Writing, Merge Over Append**: If an equivalent principle already exists in the target shard, **tighten/refine the existing clause** instead of appending redundant paragraphs.
2. **Code Over Prose**: Guard document token budgets; whenever a rule is promoted into underlying defaults, a static gate, or a runtime probe, replace long prose explanations with a single pointer line.
3. **Traceable Attribution**: Every upstream commit/PR must cite the originating Issue/PR evidence pointer so any miscalibrated rule can be reverted cleanly.
4. **Verify Against the Originating Failure**: Whenever an evolution updates underlying defaults, a static gate, or a runtime/test probe, run it against the triggering failure case (or minimal counterexample) before closing to prove it genuinely catches or eliminates the defect.

## 4. Dual-Speed Distribution (Hot-Sync Now, Cascade Later)

1. **Hot-Sync (Immediate, Active Downstream Workspace Only)**: Once merged upstream, sync into the **currently active downstream workspace** via `template-sync` / `subrepo-sync` so the next round immediately benefits.
2. **Fleet-Wide Cascade (Batched, Zero PR Spam)**: Never broadcast a PR to all 20+ repos for a single distilled rule; batch fleet-wide propagation at milestone closeout or scheduled sync waves (`discover-dependents.mjs` + `template-sync`).
<!-- PENGJ_TEMPLATE_END -->