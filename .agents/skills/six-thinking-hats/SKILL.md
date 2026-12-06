---
name: six-thinking-hats
description: >-

  Multi-perspective advisory board powered by Edward de Bono's true Parallel Thinking (Six Thinking Hats): the main agent acts as Blue Hat Facilitator convening N subagents (default 5) who all wear the SAME hat simultaneously each round, streaming structured minutes to a dedicated GitHub Issue meeting room and closing it with an actionable verdict. Use when tackling ambiguous requirements, complex architectural tradeoffs, UX pain points, workflow optimization, or any decision that benefits from stepping outside a single engineering perspective.
  Triggers: six-thinking-hats, six hats, parallel thinking, advisory board, council, multi-perspective review, de bono, workshop.

---

<!-- PENGJ_TEMPLATE_START -->

# Six Thinking Hats Advisory Board (Parallel Thinking Workshop)

Convene a structured multi-perspective advisory board to dissect ambiguous requirements, architectural tradeoffs, UX/product pain points, or workflow bottlenecks and produce high-confidence, actionable conclusions.

## Core Iron Laws

1. **True de Bono Parallel Thinking (All Same Hat Simultaneously)**:
   - **NEVER** assign different hats to different panelists to debate each other (e.g., "Alice is Black Hat, Bob is Yellow Hat"). That creates adversarial debate, not parallel thinking.
   - **EVERY panelist wears the EXACT SAME hat simultaneously** in each round, contributing from their own distinct persona/perspective. Only after the current hat round finishes does the entire room switch together to the next hat.
2. **Blue Hat Facilitator + Standing Panelists**:
   - **Main Agent = Blue Hat Facilitator**: defines the agenda and problem framing, composes the panel, enforces hat discipline, dispatches parallel subagents per round, publishes live minutes to the GitHub Issue, and delivers the final synthesis and verdict.
   - **Subagents = Standing Panelists** (default **5**, elastically adjusted to **3–7** based on topic complexity and subagent budget): each panelist represents a distinct viewpoint/persona throughout the workshop.
3. **Flexible Panel Composition (Zero Hardcoded Roles)**:
   - This skill **never** mandates fixed titles (do not mechanically force "Designer + Architect + QA").
   - Choose, combine, or invent roles purely based on the problem at hand. Consult the optional [Role Reference Pool](references/role-pool.md) for inspiration—especially **real user personas across usage depths and industries** to close the blind spot of engineering-only discussions.
4. **GitHub Issue Meeting Room (Live Audit Trail & Clean Closeout)**:
   - Every workshop runs inside a dedicated GitHub Issue so humans can open the Issue at any time and watch who is wearing which hat, what perspectives surfaced, and where the session stands.
   - Close the meeting Issue immediately after posting the Blue Hat final verdict.

## Standard Hat Sequence

Run the full sequence by default; trim or reorder only when the topic clearly warrants a focused variant (while strictly preserving the all-same-hat-in-parallel law):

1. **🔵 Blue Hat (Framing & Charter)** — Facilitator states the exact problem, facts/context pointers, success criteria, panel roster, and hat sequence.
2. **⚪ All White Hat (Facts, Data & Gaps)** — Pure objective facts, verified constraints, observed behavior, metrics, and explicit "what we do not know yet" gaps. Zero opinions or speculation.
3. **🔴 All Red Hat (Intuition, Gut Feelings & Friction)** — Immediate emotional reactions, first impressions, annoyance, delight, trust/anxiety signals. **No logical justification required**—raw human instinct is the point.
4. **⚫ All Black Hat (Risks, Failure Modes & Deal-Breakers)** — Edge cases, regressions, adoption blockers, security/privacy pitfalls, maintenance traps, and reasons a proposal could fail.
5. **🟡 All Yellow Hat (Value, Strengths & Leverage)** — Concrete benefits, compounding advantages, user delight, feasibility under best-case execution, and high-leverage opportunities.
6. **🟢 All Green Hat (Breakthroughs, Alternatives & Creative Reframing)** — Novel designs, third-way solutions that dissolve Black Hat blockers while preserving Yellow Hat gains, lateral ideas, and bold simplifications.
7. **🔵 Blue Hat (Final Synthesis, Arbitration & Closeout)** — Reconcile tensions, lock clear recommendations, map action items (Spec / ADR / Ticket / Prototype), and close the meeting Issue.

> **Focused Variants (Optional)**:
> - *UX / Experience Diagnosis*: `Blue → White → Red → Black → Green → Blue`
> - *Risk & Architecture Audit*: `Blue → White → Black → Yellow → Green → Blue`
> - *Opportunity / Brainstorm*: `Blue → White → Yellow → Green → Black → Blue`

## End-to-End Execution Protocol

### Step 1: Open the GitHub Issue Meeting Room
Create a dedicated meeting Issue following the repository's Issue conventions:
- **Title**: `docs(advisor): <concise topic title>` (or the repo's matching convention when under a Wayfinder map).
- **Labels & Assignee**: Apply the repo's managed label (typically `ticket:docs`, or `wayfinder:grilling` if linked to a Wayfinder map) and `--assignee @me`.
- **Native Status**: If the repo uses `gh-issue-ops.mjs`, transition native Status to `In progress`.
- **Issue Body**: Include:
  1. `## Topic & Goal` — concise problem framing and decision needed;
  2. `## Context & Evidence Pointers` — links to relevant code, docs, specs, or issues;
  3. `## Advisory Panel` — table of the N selected panelists (Name/Role, Core Lens, Why Selected);
  4. `## Planned Hat Sequence` — checklist of hat rounds to run.

### Step 2: Run Each Hat Round in Parallel & Stream to Issue
For each active hat (`White`, `Red`, `Black`, `Yellow`, `Green`):
1. **Dispatch panelists in parallel**: Give each panelist subagent (or batched parallel dispatch when conserving subagent budget) their persona, the topic pointer, a concise summary of prior rounds, and the **strict single-hat instruction** for the current round.
2. **Enforce Hat Purity**: Reject or trim off-hat drift (e.g., Black Hat criticism sneaking into Green Hat brainstorming, or unverified speculation in White Hat).
3. **Publish Round Minutes via `gh issue comment <N>`**: Immediately post a structured comment for the completed hat:
   ```markdown
   ## 🎩 <Hat Emoji> <Hat Name> Round (<Focus>)

   ### Panelist Contributions
   - **<Role 1>**: <concise, concrete points from this role's lens>
   - **<Role 2>**: <concise, concrete points from this role's lens>
   ...

   ### 🔵 Blue Hat Round Synthesis
   - **Convergences**: <shared signals across multiple roles>
   - **Key Tensions / Blind Spots Surfaced**: <notable contrasts>
   - **Carry-Forward to Next Hat**: <1–2 focal threads>
   ```

### Step 3: Blue Hat Final Verdict & Issue Closeout
After the final creative/analytical hat completes:
1. Post the **Blue Hat Final Synthesis** comment via `gh issue comment <N>` containing:
   - **Executive Verdict**: 2–4 crisp sentences answering the core question.
   - **Decision & Prioritized Action Plan**: Concrete recommendations ready to feed directly into `to-spec`, ADR drafting, `wayfinder`, or implementation tickets.
   - **Key Risks & Mitigations**: Top Black Hat risks paired with Green Hat mitigations.
   - **Open Unknowns Requiring Empirical Verification**: Any White Hat gaps that should trigger `research` or `prototype`.
2. **Close the Meeting Issue**:
   - Run `gh issue close <N> --reason completed`.
   - If the repo uses `gh-issue-ops.mjs`, update native Status to `Done` (`node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs set-status --issue <N> --status Done`).
3. Return the distilled verdict and the meeting Issue URL to the caller (or upstream `autopilot` / `to-spec` workflow).

## Progressive Reference

- **Optional Multi-Dimensional Role Pool** (real users across proficiency depths & industries + domain/engineering specialists): [references/role-pool.md](references/role-pool.md)

<!-- PENGJ_TEMPLATE_END -->