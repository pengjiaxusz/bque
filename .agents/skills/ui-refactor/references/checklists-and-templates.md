# UI Refactor Checklists & Artifact Templates

Reusable, framework-agnostic templates for `ui-refactor` stages. Keep every artifact concise, factual, and free of cross-stage contamination.

## 1. Stage 0 — `UI-Intent Spec` Template (Legacy-Layout-Free)

> **Hard Check before saving**: Verify zero mentions of legacy sidebar/tab geometry, old Rust/TS/CSS view file paths, or legacy widget names.

```markdown
# UI-Intent Spec: <Surface / Domain Name>

## 1. User Goals & Primary Jobs-To-Be-Done
- Primary job (80% frequency): ...
- Secondary jobs (15% frequency): ...
- Rare / admin jobs (5% frequency): ...

## 2. Core Task Flows (Ordered by Frequency)
1. **<Flow Name>**: Trigger -> Required Inputs -> System Feedback -> Completion State (Target: <= N steps)
2. ...

## 3. Information Architecture & Data Entities
- Primary entity: <fields, priority tier: primary / secondary / detail-on-demand>
- Actions & prominence: <at most 1 primary CTA per view; list secondary/destructive actions>

## 3.5 Entity Lifecycle & Behavior Audit Matrix (`ui-design` L0 `§9.1`–`§9.6`)
| Entity | Create | Read | Edit | Delete | Toggle | Undo / Cancel | Behavior Gaps Found (No Explicit Immutability Comment) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| `<Entity>` | Y/N | Y/N | Y/N | Y/N | Y/N | Y/N | `None` or `Behavior Gap: <missing action -> fix in this run>` |

## 4. 4-State Stress Dataset
- **Empty**: <zero-item scenario + recommended onboarding CTA>
- **Normal**: <typical 5–10 realistic items with varied lengths>
- **Dense / Overflow**: <100+ items, 80-char paths/titles, long CJK/ASCII strings, multiple active statuses>
- **Loading / Error**: <in-flight progress/rate/ETA + recoverable error state with retry>

---
## [IMPLEMENTER-ONLY] Engineering Contract Anchors (DO NOT pass to Prototyper)
- Commands / APIs that must remain reachable: `...`
- Automation / a11y selectors or IDs to preserve: `...`
- Localization / i18n dictionary boundaries: `...`
- Mandatory regression tests: `...`
```

## 2. Stage 2 — `UX Critic` Scorecard & Evidence Receipt

```markdown
# UX Critique — Round <k>/<max>

## Interaction Evidence (Playwright / Headless Browser)
- Variants tested: A, B, C
- Viewports & Themes: Desktop + Narrow (<920px), Light + Dark
- 4 Stress States verified: Empty / Normal / Dense / Loading-Error
- Task Step Counts: Flow 1 = X steps, Flow 2 = Y steps
- Adversarial Lifecycle Check: Create -> Edit -> Toggle -> Delete -> Cancel/`Esc` -> Undo -> Empty/Duplicate input = PASS/FAIL
- Overflow & Nav Clipping Check: Root `scrollWidth <= clientWidth` + nav/header child bounding boxes & visibility (catches `overflow: hidden` silent truncation) = PASS/FAIL
- Live interactive preview (recommended via `pengjiaxusz/static-previews` — sanitized export copy for private repos; keeps local/private draft unsanitized): `<https://pengjiaxusz.github.io/static-previews/p/YYYYMMDD-xxxxxxxxxxxx/index.html or N/A>`
- Screenshots attached (all evaluated variants A/B/C under the same viewport, theme, and stress state—never only the winner):
  - Variant A: `<file path or user-attachments URL>`
  - Variant B: `<file path or user-attachments URL>`
  - Variant C (if applicable): `<file path or user-attachments URL>`

## 6-Dimension Rubric (1–5; pass requires >= 4 on all & 0 S0/S1)
| Dimension | Variant A | Variant B | Variant C | Notes |
| :--- | :---: | :---: | :---: | :--- |
| Visual Hierarchy | /5 | /5 | /5 | |
| Density & Spacing | /5 | /5 | /5 | |
| Alignment & Consistency | /5 | /5 | /5 | |
| Visual Restraint (Low Noise) | /5 | /5 | /5 | |
| Task Flow Efficiency | /5 | /5 | /5 | |
| Behavioral Integrity & Ergonomics (`§9.1`–`§9.6`) | /5 | /5 | /5 | |

## S0/S1 Blockers (Must be 0 to pass)
- None / <exact defect + viewport/state + screenshot pointer>

## Mandatory Weakest-Points Critique (>= 2 items even on approval)
1. <weakest area #1 + why acceptable or what to fix>
2. <weakest area #2 + why acceptable or what to fix>

## Verdict
- Decision: `ITERATE` | `APPROVE (<Variant or Hybrid>)` | `ESCALATE_TO_HUMAN`
```

## 3. Stage 3 — `Feasibility Mapping Ledger` (`🟢` / `🟡` / `🔴`)

```markdown
# Feasibility Mapping Ledger: <Surface Name>

| Prototype Region | Intended Behavior / Visual | Framework Mapping | Status | Notes / Expected Delta |
| :--- | :--- | :--- | :---: | :--- |
| Top command bar | Compact action row + 1 primary CTA | Standard toolbar + primary button | 🟢 | Direct 1:1 |
| Detail panel | Elevated frosted card | Standard surface panel + semantic tokens | 🟡 | Converges to native chrome; layout identical |
| Custom split-timeline | Interactive drag scrubber with inline mini-graph | No native widget | 🔴 | In `/go`: fallback to standard list + open `ui-gap` Issue |
```

## 4. Async `ui-gap` Issue Template (Non-Blocking `/go` Mode)

> **Hard Check before opening / closing Stage 5**: Every `🔴` gap item MUST have its own paired screenshots (Ideal Prototype vs. Real-App Fallback under the same page/viewport/theme; include all compared variants/tiers if multi-option). Zero unpictured items, zero same-variant-only fake comparisons, and zero unresolved "screenshots TBD" placeholders.

```markdown
## Summary
During automated UI refactoring of `<surface>` (parent Spec `#<N>`), the approved HTML prototype included `<K>` visual/widget capability gap(s) beyond the current UI framework's standard widgets. Per non-blocking `/go` rules, implementation safely fell back to standard widgets (zero unauthorized custom styling) and logged this decision sheet for your review.

## Gap `<#1>`: <Plain-Language Title>
- **Plain-Language Delta (User View)**: <1–2 plain sentences explaining what looks or feels different to the user between the ideal design and the shipped fallback—no raw API jargon here.>
- **Live Interactive Preview (Recommended)**: `<https://pengjiaxusz.github.io/static-previews/p/YYYYMMDD-xxxxxxxxxxxx/index.html>` *(sanitized export copy if private repo; allows toggling all compared variants/tiers directly)*
- **Visual Comparison (Same Page / Viewport / Theme)**:
  | State / Option | Screenshot | What to Look At |
  | :--- | :--- | :--- |
  | **Ideal Prototype** (add rows for Variant B/C or each tier if multi-option) | `<attached WebP>` | `<exact visual/behavioral cue>` |
  | **Shipped Fallback (Current Standard Widgets)** | `<attached WebP>` | `<how it looks/behaves today>` |
- **Missing Framework Capability & Effort**: <concise technical gap + upstream vs. local effort estimate>

## Suggested Next Actions (Close if fallback is good enough)
- [ ] **Option A (Recommended if reusable)**: Add/upgrade standard widget in upstream UI framework (`<framework-repo>`), then adopt here.
- [ ] **Option B (Local exception)**: Authorize scoped custom styling on this surface only.
- [ ] **Option C (No action)**: Close this Issue to keep the shipped standard-widget version.
```