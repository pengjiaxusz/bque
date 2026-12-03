---
name: ship
description: >-
  End-to-end delivery pipeline: run interactive grill-with-docs until consensus, then automatically execute to-spec, to-tickets, and implement-spec through PR Ready for Review.
disable-model-invocation: true
---

# Ship (End-to-End Pipeline)

Orchestrate the full delivery pipeline from idea to Ready-for-Review PR in one invocation:

`grill-with-docs (HITL)` → **consensus gate** → `to-spec` → `to-tickets` → `implement-spec` (AFK autopilot).

The issue tracker configuration should already be provided. If not, tell the user to run `/setup-matt-pocock-skills`.

## Phase 1: Interactive Grilling & Domain Modeling (HITL)

1. Invoke the Skill tool twice: first `"grilling"`, then `"domain-modeling"`.
2. Drive the design tree round by round until the frontier is empty. Update `GLOSSARY.md` and propose ADRs as concepts crystallize.
3. **Fold test-seam alignment into the final grilling round**: before closing Phase 1, propose the high-level test seams (preferring existing seams, as few as possible) so Phase 2 needs zero extra stops.
4. Do **not** auto-answer grilling questions on the user's behalf. Wait for explicit user confirmation that consensus is reached and autopilot may begin.

## Phase 2: Publish Spec (AFK)

Once the user confirms consensus, execute `/to-spec` rules **without pausing for further confirmation**:

1. **In-place upgrade**: if the conversation started from an existing idea issue, update that issue in place (normalize title to `spec(<scope>): <concise title>`, preserve original idea notes under Further Notes, replace body with the structured spec). Otherwise create a new spec issue.
2. Apply label `spec` (never `ready-for-agent` or GitHub default noise labels like `enhancement`).
3. Ensure native status is `Backlog` via `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs set-status`.

## Phase 3: Split & Publish Tickets (AFK)

Proceed directly to `/to-tickets` rules **without pausing for slice review**:

1. Split the spec into vertical tracer-bullet tickets (or expand–contract sequence for wide refactors).
2. Name every ticket `<type>(<scope>): [i/N] <end-to-end behavior>` (`<type>` in `feat|fix|refactor|test|docs|chore`). Never leak internal grilling question numbers (e.g., `Q1, Q2`) into titles.
3. Create tickets in dependency order (blockers first), tagging each with `ticket:<type>` (no `ready-for-agent`).
4. Use `gh-issue-ops.mjs` deterministically for every ticket:
   - `link-sub-issue --parent <spec> --child <ticket>` (verified; never silently fall back to text `Part of #N`)
   - `link-blocked-by --child <ticket> --blocker <blockers>` (verified; never silently fall back to text `Blocked by`)
5. Once all tickets are created and verified, transition the **spec and all tickets** to `Todo` via `gh-issue-ops.mjs set-status --status "Todo"`. Never bulk-set tickets to `In progress`.
6. Run `gh-issue-ops.mjs verify-spec --spec <spec>` to confirm 100% link and status integrity before coding starts.

## Phase 4: Implement Spec & Open PR (AFK)

Proceed directly to `/implement-spec`:

1. Read the verified task graph and create the integration branch.
2. Dispatch fresh-context implementer subagents in isolated worktrees for frontier tickets (`blocked_by == 0`).
3. **Strict WIP status**: flip a ticket to `In progress` (and the parent spec on the first ticket) via `gh-issue-ops.mjs set-status` **only when** its implementer subagent actually starts.
4. Merge completed tickets into the integration branch via merger subagents, open a draft PR after the first merge closing the spec and all tickets, and immediately dispatch newly unblocked frontier tickets.
5. After all tickets land on the integration branch, transition the **spec and all completed tickets** to `In review` via `gh-issue-ops.mjs set-status --status "In review"`, run `code-review`, and fix all findings in a fresh implementer subagent.
6. Mark the PR **Ready for Review**, clean up implementer worktrees, and report the final PR URL, spec/ticket summary, and verification results to the user.