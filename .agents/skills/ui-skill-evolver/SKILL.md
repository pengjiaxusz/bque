---
name: ui-skill-evolver
description: >-
  Dedicated fresh-context subagent skill for upstream-first UI skill self-iteration: distills human UI critiques or recurring UX Critic / Parity QA defects into first-principles design rules or static lint gates, updates the upstream single source of truth (template repo or upstream UI framework repo—never patching downstream .agents/skills/ directly), prevents bloat via deduplication/pruning, hot-syncs back into the active downstream workspace for immediate reuse, and returns a <= 5-line receipt.
  Triggers: /ui-skill-evolver, ui-skill-evolver, evolve UI skill, distill UI lesson, self-iterate design skill.
---

<!-- PENGJ_TEMPLATE_START -->
# UI Skill Evolver — Independent Upstream Self-Iteration Subagent

Turns recurring UI failures and human design critiques into permanent, first-principles improvements in the **upstream single source of truth**—without polluting the main working agent's context.

## 1. Isolation & Invocation Contract

- **Always a Dedicated Fresh Subagent**: Never run upstream skill editing, template syncing, or cross-repo git operations inside the main feature/refactor agent. The caller dispatches a dedicated **`Skill Evolver`** subagent passing only a **<= 10-line Lesson Payload**:
  ```markdown
  - Source: <human_critique | ux_critic | parity_qa | code_review>
  - Severity & Recurrence: <S0/S1/S2> | <first_seen | recurring_N_times>
  - Phenomenon: <1–2 sentences describing what looked ugly, confusing, or broken>
  - Evidence Pointer: <Issue/PR URL or screenshot path>
  - Active Downstream Workspace: <path + current branch>
  ```
- **Ultra-Short Return Receipt**: Retire immediately after returning **<= 5 lines**:
  - Updated upstream repo & commit/PR
  - Distilled rule / static gate added or merged
  - Hot-sync status for active downstream workspace (`SYNCED` | `SKIPPED`)

## 2. Confidence Gate (Prevent Upstream Pollution)

Before touching any upstream repository, check eligibility:
- **Human UI Critique (`human_critique`)**: **High confidence — always eligible** for first-principles distillation.
- **Automated Findings (`ux_critic`, `parity_qa`, `code_review`)**: Eligible **ONLY** if severity is **`S0/S1`** OR the same root-cause pattern has recurred **`>= 2` times** across pages/rounds. One-off minor quirks stay in the local project Issue and MUST NOT pollute upstream skills.

## 3. Three-Step First-Principles Distillation

### Step 1 — Abstract Phenomenon to First Principles
- **Hard Prohibition**: NEVER record project-specific, page-specific, or one-off fixes (e.g., *"don't put page X's button on the bottom right"*).
- Ask *"Why did this look wrong or behave awkwardly?"* covering both **Appearance** and **Behavior** (e.g., CRUD symmetry, reversibility, friction calibration), and express the invariant at the first-principles level—anchoring to established canonical principles (Norman, Cooper, Nielsen, Fogg, *Refactoring UI*) where applicable instead of inventing verbose ad-hoc prose.

### Step 2 — Route Strictly to the Upstream Single Source of Truth
NEVER edit downstream `.agents/skills/` directly (they are managed template/subrepo projections and will be overwritten). Route by ownership:

| Rule Category | Upstream Single Source of Truth | Preferred Artifact |
| :--- | :--- | :--- |
| Mechanically checkable invariant (hardcoded colors, banned layout primitives, badge overflow, unauthorized custom styling) | Template gate / framework static check script | **Static lint / gate rule FIRST** (prune redundant prose) |
| Framework-agnostic visual/UX principle or anti-pattern | Top-level template repo (`ui-design` L0: `14-antipatterns.md`, `13-audit-rubric.md`, or matching L0 slice) | Concise rule + positive/negative contrast |
| Framework-specific widget selection, density, overlay, or styling rule | Top-level template layer for that UI framework (e.g., `unbound-ui-design`) or upstream UI framework repo | Matching framework design reference slice |
| Workflow / review / QA blind spot | Top-level template repo (`ui-refactor`, `code-review`, `qa-accept`, `go`) | Tightened gate or checklist item |

### Step 3 — Anti-Bloat, Deduplication & Provenance
1. **Read target slice first**: If an existing rule already covers the root cause, **sharpen or strengthen the existing rule** instead of appending a duplicate bullet.
2. **Consolidate & Prune**: Keep each reference slice compact. Whenever a rule is promoted into an automated static gate/lint, trim the corresponding prose down to a one-line pointer.
3. **Provenance**: Include the originating Issue/PR reference in the upstream commit message so any misfired rule can be audited or reverted cleanly.

## 4. Two-Speed Distribution (Fast Local Reuse, Zero PR Spam)

1. **Hot Sync (Immediate — Active Downstream Repo Only)**:
   - After committing/merging the upstream skill update, immediately sync the updated skill back into the **active downstream workspace** (via the project's `template-sync` / `subrepo-sync` mechanism) so the very next Prototyper, Implementer, or QA subagent benefits immediately.
2. **Federation Cascade (Deferred — All Other Downstream Repos)**:
   - Do **not** spam PRs across every downstream repository on every single incremental UI lesson. Defer full federation propagation (via `discover-dependents.mjs` + `template-sync`) to milestone closure or a batched sync pass.
<!-- PENGJ_TEMPLATE_END -->