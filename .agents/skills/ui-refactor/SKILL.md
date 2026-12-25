---
name: ui-refactor
description: >-
  Framework-agnostic clean-room multi-agent UI refactoring and prototype-to-implementation parity pipeline: isolates legacy layout anchoring bias via disposable fresh-context subagents (Intent Extractor -> Clean-Room Prototyper -> Interactive Playwright UX Critic -> Feasibility Mapper 3-state governance gate -> Implementer -> Real-App Parity & Usability QA), supports 3-tier sizing (Tier S/M/L with L-0 Global Shell Blueprint), linked multi-issue traceability, non-blocking async ui-gap escalation under /go, and immediate lesson dispatch to skill-evolver.
  Triggers: /ui-refactor, ui-refactor, UI refactor, clean-room UI redesign, prototype parity QA.
---

<!-- PENGJ_TEMPLATE_START -->
# UI Refactor — Clean-Room Multi-Agent UI Redesign & Parity Pipeline

A framework-agnostic orchestration workflow for fixing ugly, cramped, or poorly structured UIs without letting legacy layout code contaminate the redesign, while preventing HTML prototypes from diverging wildly during real framework implementation.

## 1. Core Principles

1. **Zero Legacy Contamination (Information Firewall)**: Only the Stage 0 `Intent Extractor` may read legacy UI layout code. Every downstream design agent (`Prototyper`, `UX Critic`) is physically isolated from legacy view files so it cannot anchor onto bad layouts.
2. **Strict Commander Isolation & Disposable Subagents**: The main orchestrator **NEVER executes design, coding, auditing, or backend fixes itself**—it exclusively dispatches subagents, tracks receipts/status, and routes next steps to protect its context window. Every stage—and every Critique or QA iteration—runs in a **fresh context window** and retires immediately after externalizing its artifacts and returning a `<= 15`-line receipt.
3. **No Dual CSS Maintenance**: Do **not** hand-maintain a mirrored HTML component library for the target UI framework. Let HTML prototypes explore layout, information architecture (IA), hierarchy, and interaction flow freely (optionally consuming an auto-exported design-tokens CSS variable sheet if the project provides one), and enforce framework alignment through the Stage 3 `Feasibility Mapper` gate.
4. **Zero Unauthorized Custom Styling**: Implementers MUST NOT bypass standard UI framework widgets with ad-hoc low-level custom drawing/styling unless explicitly approved via a `🔴` decision.
5. **Appearance + Behavior Dual Pillar (Canonical Anchors)**: UI quality requires both **Appearance** (*Refactoring UI*, Bringhurst, Müller-Brockmann, Tufte) and **Behavior** (*The Design of Everyday Things* by Don Norman, *About Face* by Alan Cooper, Fogg Behavior Model / *Tiny Habits*, *Don't Make Me Think*, Jakob Nielsen's 10 Usability Heuristics). Both HTML prototypes and real builds MUST be visually inspected and interactively exercised across positive AND adversarial lifecycle flows—never judged from source code alone.
6. **Scope-Driven Resolution of Behavioral & Underlying Gaps (Unified Rule)**: Whenever an irrational behavioral defect is discovered (e.g., users can insert/disable an item but cannot delete it) and the codebase has **no explicit design comment or spec** justifying that restriction, treat it as a real design bug and **fix it end-to-end in the same run** (never punt to the user or defer). Task splitting is driven strictly by **task size / blast radius**, never by task category (UI vs. backend): small scope -> fix directly inside the Implementer subagent with no extra Issue; large scope -> split child Issue(s) and dispatch fresh subagent(s) to finish them all within the same run. Apply the **Pit-of-Success** rule: when a UI defect stems from silent failure (e.g., unresponsive buttons) or caller misuse of an underlying UI/engine framework, root-cause and harden the underlying framework, shared control, or default behavior instead of merely patching a single page.

## 2. Three-Tier Adaptive Sizing

Choose the smallest tier that matches the blast radius:

| Tier | Scope | Workflow |
| :--- | :--- | :--- |
| **Tier S (Small Widget / Local Tweak)** | Single dialog, status item, spacing/alignment fix | Skip clean-room extraction & HTML prototype. Mandatory mount of matched `ui-design` + framework design skill -> Implement -> 1-round real-app screenshot & control-tree check. |
| **Tier M (Single Page / Module Overhaul)** | Redesigning or building 1 page or self-contained workspace | Compact clean-room: Stage 0 (`Intent Extractor`) -> Stage 1 (2 HTML variants) -> Stage 2 (`UX Critic`, max 2 rounds) -> Stage 3 (`Feasibility Mapper`) -> Stage 4 (`Implementer`) -> Stage 5 (`Parity QA`, max 2 rounds). |
| **Tier L (Global / Multi-Page IA Overhaul)** | Whole-app shell, navigation topology, and multiple domain pages | Two-wave clean-room: **L-0 Global Shell & Design Blueprint** first (locks navigation topology, density allocation per surface, shared headers/toolbars/drawers/empty-state conventions into a Project UI Master Blueprint), then **L-1 Domain Pages** in parallel wearing that Master Blueprint (3 HTML variants, max 3 Critique rounds, max 3 Parity QA rounds). |

## 3. Six-Stage Clean-Room Pipeline

### Stage 0 — Intent Extractor & Behavioral Auditor (Read-Only Legacy; Retires Immediately)
- **Context**: The **only** subagent permitted to read legacy UI code.
- **Outputs** (saved to the `intent` child Issue or external artifact dir; templates in `references/checklists-and-templates.md`):
  1. **`UI-Intent Spec` (Pure Behavior, IA & Behavioral Audit Contract)**: User goals, task flows, high- vs. low-frequency action hierarchy, data entities, state transitions, AND an **Entity Lifecycle & Behavior Audit Matrix** (Create / Read / Update / Delete / Toggle / Undo / Reset per `ui-design` L0 `09-behavior-and-interaction.md`). Actively flag missing or awkward behaviors (`Behavior Gap`, e.g., insert-without-delete with no intentional immutability comment) as mandatory fixes in the spec—never passively transcribe broken legacy behavior. **Hard Prohibition**: MUST NOT describe legacy layout geometry, old tab/sidebar splits, or legacy view filenames.
  2. **4-State Stress Dataset**: Concrete realistic payloads for **(1) Empty**, **(2) Normal**, **(3) Dense / Long-Text Overflow**, and **(4) Loading / Error** states (defeats "beautified mock data" prototypes).
  3. **Engineering Contract Anchors (Isolated from Prototyper)**: Command/API bindings, automation/accessibility IDs, keyboard shortcuts, and i18n keys that implementation must preserve so refactoring UI does not break automation or test suites.

### Stage 1 — Clean-Room Prototyper (Blind to Legacy Code)
- **Inputs**: `UI-Intent Spec` + 4-State Stress Dataset + Project UI Master Blueprint (if Tier L) + matched `ui-design` / framework design skill + optional auto-exported design tokens CSS. **MUST NOT** receive legacy UI paths or Engineering Contract Anchors.
- **Outputs**: **2–3 structurally distinct interactive HTML prototypes** (stored on a throwaway `prototype/<slug>` branch or temp artifact dir, never merged to default branch).
  - Structural differences only (different IA, navigation, or primary interaction model—never color-only wallpaper variants).
  - Built-in lightweight floating bar to switch **Variants**, **4 Stress States**, **Light / Dark Theme**, and **Target Viewport Presets** (desktop + narrow/compact).

### Stage 2 — Interactive UX Critic (Fresh Context Every Round)
- **Execution**: Launch the HTML prototype in a headless browser (e.g., Playwright). Execute both core positive tasks AND **adversarial lifecycle checks** (create -> edit -> toggle -> delete -> cancel/`Esc` rollback -> undo -> empty/duplicate input) across **all 4 stress states**, **light/dark themes**, and **desktop + narrow viewports**. Capture before/after screenshots, record actual click step counts, and check overflow/clipping (assert nav/header child bounding boxes and visibility inside `overflow: hidden` flex bars—never rely solely on root `scrollWidth <= clientWidth`).
- **Complete Multi-Variant Preview Parity**: In the `prototype` Issue, prefer publishing a clickable live interactive HTML preview (see **Section 4.5 — Public Preview Publishing**) so reviewers can switch Variants A/B/C, 4 stress states, themes, and viewports directly, AND attach side-by-side screenshots of **every evaluated variant (Variant A, B, C)** captured under the **exact same viewport, theme, and stress state**. **Hard Prohibition**: Never attach multiple state shots of only the winning variant (e.g., Variant A expanded/collapsed) while omitting Variant B/C screenshots, which makes structural tradeoffs unreadable to human reviewers.
- **Evaluation**: Score against the **6-dimension rubric** (Visual Hierarchy, Density/Spacing, Alignment/Consistency, Visual Restraint, Task Flow Efficiency, and **Behavioral Integrity & Ergonomics**; 1–5 each) using `ui-design` L0 (`09-behavior-and-interaction.md`, `13-audit-rubric.md`, `14-antipatterns.md`). Behavioral defects (insert-only traps, dead ends, unconfirmed destructive wipes, silent edit discard, dishonest controls) are **S0/S1 blockers**.
- **Mandatory Critique Quota**: Even when recommending approval, MUST identify at least **2 weakest areas or edge risks** and explain why they are acceptable—prevents rubber-stamping.
- **Convergence & Circuit Breaker**:
  - **Pass**: `0` S0/S1 usability/behavioral/layout blockers + all **6** rubric dimensions `>= 4/5` + no new structural defects across consecutive rounds.
  - **Hard Cap**: Max **3 rounds** (2 for Tier M). If still divergent at cap: in interactive mode, present top-2 screenshots & tradeoffs to the human; in `/go` autonomous mode, pick the highest-scoring variant with zero S0/S1 blockers and record rejected tradeoffs in the `prototype` Issue.

### Stage 3 — Feasibility Mapper (Pre-Implementation Governance Gate)
- **Inputs**: Approved HTML prototype + target UI framework's real widget/token APIs and framework design skill.
- **Output**: **Feasibility Mapping Ledger** classifying every UI region/component into one of three states:
  - `🟢 Native Direct`: Maps 1:1 to existing standard framework widgets & semantic tokens. Implement directly.
  - `🟡 Framework-Styled Adaptation`: Preserves 100% of layout topology, IA, and interaction flow, while visual skin converges to native framework chrome/tokens. **Document expected visual deltas explicitly** before coding so delivery never feels like a surprise.
  - `🔴 Beyond Framework / Custom Required`: The HTML prototype achieved a noticeably better widget or visual treatment that standard framework widgets cannot express.
    - **Interactive Chat Mode**: Pause and ask the human to choose: (1) accept standard-widget fallback, (2) upstream the new widget/style into the UI framework first, or (3) authorize scoped local custom styling.
    - **Autonomous `/go` Mode (Non-Blocking)**: **NEVER pause or block the pipeline.** Strictly fall back to existing standard framework widgets (**zero unauthorized custom styling**), continue shipping, and open an async **`ui-gap`** (`ready-for-human`) GitHub Issue for human post-review in Phase 4. **Visual Evidence Gate (Zero Missing / Fake Comparisons)**:
      1. **Every single `🔴` gap MUST have dedicated, focused visual proof**—never leave any gap item screenshot-free or pad with unrelated general-page screenshots.
      2. **True paired comparison only**: Never paste two states of the same variant (e.g., Variant A open vs. closed) as a "comparison". Each gap MUST pair **(a) Ideal Prototype evidence** (prefer a clickable live interactive HTML preview link via Section 4.5 showing all relevant options/tiers such as 3 density levels or Variant A/B/C, plus focused prototype shot(s)) with **(b) Real-App Fallback shot** (same page, viewport, and theme showing what shipped today), led by **1–2 plain-language sentences** explaining the visible user-facing difference before any framework API details.
      3. **Stage 5 Mandatory Backfill**: Either open the `ui-gap` Issue once Stage 5 captures real-app fallback shots, or if pre-opened in Stage 3, Stage 5 `Parity QA` MUST backfill every missing real-app fallback shot before closing Stage 5 (zero lingering "screenshots TBD" placeholders).

### Stage 4 — Implementer
- **Inputs**: `UI-Intent Spec` + Engineering Contract Anchors + Approved Prototype (screenshots + structure) + Feasibility Mapping Ledger + matched `ui-design` & framework design skill.
- **Discipline**: Implement clean production code preserving all Engineering Contract Anchors. **Hard Prohibition**: No ad-hoc custom low-level drawing/styling outside explicitly approved `🔴` ledger entries.
- **Live-Wiring & Visibility Guardrail**: Default module-local skeleton primitives to `pub(crate)` (avoid blanket `pub use` re-exports) so Rust `dead_code` directly flags unused helpers. Trace every new shell component and skeleton primitive to an active call site inside the main render tree (reading a config/width field alone is fake wiring). Add an L-0 shell semantic-tree/render-tree integration assertion proving the root shell actually mounts the target navigation widget and standard header. For Tier L, **L-0 shell must pass real-app pixel screenshots before starting L-1 page waves**.

### Stage 5 — Real-App Parity & Usability QA (Fresh Context Every Round)
- **Execution**: Run the real built application using the project's native automation/control harness (e.g., UI control CLI, Playwright, or `qa-accept` desktop runner). Exercise all core tasks and capture real screenshots across themes/viewports. **Real-app pixel screenshots from this branch's compiled binary are the sole PASS proof**—when desktop warm workers are full (`0/N`) or `DISPLAY` is absent, wait/retry, dispatch `live-desktop`, or emit a `BLOCKED` / `【auto-resume: ...】` anchor; **never** downgrade to headless unit-test PASS.
- **Dual Comparison**:
  1. **Prototype Parity**: Verify layout topology, IA, density profile, and task flow match the approved HTML prototype (allow minor native font/chrome differences; reject layout collapse, missing affordances, or unrecorded downgrades).
  2. **Governance, Usability & Real Behavioral Loops**: Verify adherence to the Feasibility Mapping Ledger (zero unauthorized custom styling), zero layout shift, and real end-to-end behavioral persistence (create, edit, toggle, delete, cancel/`Esc`, undo actually work against real state—no dummy buttons).
  3. **`ui-gap` Visual Closure**: If any async `ui-gap` Issue exists, verify every listed `🔴` gap has complete, paired Ideal vs. Real-App Fallback screenshots (same viewport/theme, zero unpictured items or "TBD" placeholders) before signing off Stage 5.
- **Convergence & Circuit Breaker**: Loop `Parity QA (fresh) -> Fixer` up to a hard cap of **3 rounds** (2 for Tier M). If unresolved at cap, escalate root cause in an Issue rather than looping indefinitely.

## 4. Linked Multi-Issue Traceability Graph

Keep stages cleanly separated instead of dumping everything into one giant Issue:
- **Parent Spec Issue (`ui-refactor(<scope>): ...`)**: Top-level tracker linking all phase issues and final visual closure.
- **Child 1 — `intent`**: `UI-Intent Spec` + 4-State Stress Dataset + Engineering Contract Anchors.
- **Child 2 — `prototype`**: Prototype branch pointer, Playwright screenshots (WebP via `gh --attach`), UX Critic scorecards, final selection, and Feasibility Mapping Ledger.
- **Child 3 — `impl` (1..N)**: Vertical implementation tickets referencing Child 1 & Child 2 as acceptance baseline.
- **Child 4 — `qa-parity`**: Side-by-side HTML prototype vs. real-app screenshots, interactive QA log, and fix rounds.
- **Optional Async `ui-gap` Issue(s)**: Created for unapproved `🔴` gaps in `/go` mode (`ready-for-human`), linked from Parent Spec and surfaced in Phase 4 summary.

## 4.5 Public Interactive Preview Publishing (`pengjiaxusz/static-previews`)

When sharing interactive HTML prototypes or visual comparison pages in GitHub Issues (since GitHub blocks inline HTML rendering in issue attachments), publish a live clickable preview to the public GitHub Pages bucket **`pengjiaxusz/static-previews`**:

- **Strict Source-vs-Export Isolation (Mandatory)**:
  - **Local / Private-Repo Prototype Drafts (Unsanitized)**: Prototypes kept locally or on a private repo's throwaway `prototype/<slug>` branch MUST keep real domain copy, fields, and terminology so developers can review business semantics accurately. **Never** sanitize internal/private drafts.
  - **Public Export Copy (Sanitization Mandatory for Private Repos)**: Sanitization applies **strictly and exclusively** to the exported copy pushed from a **private** repo to `pengjiaxusz/static-previews`. Before pushing the exported copy:
    1. Replace all real project, product, and organization names, file paths, API/symbol names, issue numbers, and real business data/logs with generic or meaningless placeholders (e.g., `App Shell`, `Panel A`, `Section 1`, `Item 01`, `Sample Metric 42.0 ms`, `Lorem ipsum`).
    2. Set a neutral `<title>UI Preview</title>` and strip internal comments.
    3. Only include screenshots in the public bucket if captured from a sanitized dummy-data fixture with window titles/paths cropped or masked; otherwise keep unsanitized real-app screenshots strictly inside the private repo's `user-attachments` and link only the sanitized HTML preview publicly.
  - **Public Repos**: Repositories that are already public (e.g., `unbound-ui`) do not require placeholder sanitization when publishing previews.
- **Anonymous Path, Fast Upload & 30-Day Lifecycle**:
  - Publish strictly to `main` (never create project-named branches) under an anonymous path: `p/<YYYYMMDD>-<12-hex>/index.html` -> live URL `https://pengjiaxusz.github.io/static-previews/p/<YYYYMMDD>-<12-hex>/index.html`.
  - Use an anonymous commit message: `chore: publish <YYYYMMDD>-<12-hex>` (zero project or issue identifiers).
  - Always upload via GitHub Contents API or `git clone --depth=1` (never full clone). Directories older than **30 days** are pruned weekly and history is compacted to a single orphan commit (add an empty `.keep` file inside the directory only if long-term retention is explicitly needed).

## 5. Self-Iteration Hook (`skill-evolver`)

Whenever Stage 2 (`UX Critic`), Stage 5 (`Parity QA`), or human feedback surfaces a reusable UI design lesson (S0/S1 defect, recurring `>= 2` times across pages/rounds, or any direct human UI critique), the orchestrator packs a `<= 10`-line **Lesson Payload** and dispatches an independent fresh-context **`Skill Evolver`** subagent pointing to `.agents/skills/skill-evolver/SKILL.md` so upstream skills evolve and hot-sync immediately for subsequent rounds without polluting the orchestrator's context.
<!-- PENGJ_TEMPLATE_END -->