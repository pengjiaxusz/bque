---
name: to-spec
description: >-
  Turn the current conversation into a spec and publish it to the project issue tracker: no interview, just synthesis of what you've already discussed.
disable-model-invocation: true
---

This skill takes the current conversation context and codebase understanding and produces a spec. Do NOT interview the user; just synthesize what you already know.

The issue tracker and label vocabulary should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

## Process

1. Explore the repo to understand the current state of the codebase, if you haven't already. Use the project's domain glossary vocabulary throughout the spec, and respect any ADRs in the area you're touching.

2. Sketch out the seams at which you're going to test the feature. Existing seams should be preferred to new ones. Use the highest seam possible. If new seams are needed, propose them at the highest point you can. The fewer seams across the codebase, the better - the ideal number is one.

Check with the user that these seams match their expectations. Under an autonomous top-level orchestrator such as `/go`, do **not** skip this confirmation—redirect it as a **Reverse Check-in** to the main orchestrator (Commander); when `Planner` combines `/to-spec` with `/to-tickets`, bundle testing seams + 7-section Spec skeleton (including `### Hard Constraints & Invariants` and `### Rejected Alternatives` under `## Implementation Decisions` whenever Grill or Prototype produced them) + proposed ticket breakdown into **one single-batch Reverse Check-in** before publishing.

3. Write the spec using the template below, then publish it to the project issue tracker:
   - **Title convention**: `spec(<scope>): <concise title>` (optionally append `(ADR-XXXX)` when anchored to an ADR). Never leak internal grilling question numbers (e.g., `Q1, Q2`) into titles.
   - **Local preflight & creation**: Prefer `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs create-issue --title "..." --body-file <path> --labels spec --status "Backlog"` so zero-network local preflight validates the 7 required sections, ≥1 numbered user story, and zero concrete source file paths before calling GitHub APIs. Pass `--draft` **only** when opening an unfinalized QA draft spec during accumulation; finalized specs MUST pass `verify-issue` / `verify-spec` without `--draft`.
   - **In-place upgrade**: if the conversation originates from an existing idea issue (or the user passed an issue number/URL), **update that issue in place** (`gh issue edit <n> --title ... --body ...`)—normalizing its title, replacing the body with the structured spec, and preserving key original idea notes under Further Notes. Do NOT create a duplicate issue.
   - **Labels, Status & optional Milestone**: apply label `spec` via `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs ensure-labels --issue <n> --labels spec` (do NOT apply `ready-for-agent` or GitHub default noise labels like `enhancement`). Keep native status at `Backlog` (`gh-issue-ops.mjs set-status --issue <n> --status "Backlog"`) until `/to-tickets` breaks it down. When the initiative uses phase/wave Milestones (e.g., `M1: Wave 1`), attach `--milestone "<title>"` on `create-issue` (or `set-milestone` on in-place upgrades) so downstream tickets inherit it automatically; small single-feature repos omit Milestone with zero overhead.

<spec-template>

## Problem Statement

The problem that the user is facing, from the user's perspective.

## Solution

The solution to the problem, from the user's perspective.

## User Stories

A LONG, numbered list of user stories. Each user story should be in the format of:

1. As an <actor>, I want a <feature>, so that <benefit>

<user-story-example>
1. As a mobile bank customer, I want to see balance on my accounts, so that I can make better informed decisions about my spending
</user-story-example>

This list of user stories should be extremely extensive and cover all aspects of the feature.

## Implementation Decisions

A list of implementation decisions that were made. This can include:

- The modules that will be built/modified
- The interfaces of those modules that will be modified
- Technical clarifications from the developer
- Architectural decisions
- Schema changes
- API contracts
- Specific interactions

Do NOT include specific file paths or code snippets. They may end up being outdated very quickly.

Exception: if a prototype produced a snippet that encodes a decision more precisely than prose can (state machine, reducer, schema, type shape), inline it within the relevant decision and note briefly that it came from a prototype. Trim to the decision-rich parts, not a working demo, just the important bits.

### Hard Constraints & Invariants

Non-negotiable architectural redlines and performance, security, or interface invariants (citing relevant ADRs).

### Rejected Alternatives

Evaluated options that were ruled out and the evidence-backed rationale, preventing implementers from re-entering dead ends.

*(For simple manual `/to-spec` runs without clear tradeoffs, omit empty subsections to avoid "None / N/A" boilerplate; under `/go` after Grill or Prototype, `Planner` MUST populate both subsections with the residual constraints and rejected options from the Grill Decision Record.)*

## Testing Decisions

A list of testing decisions that were made. Include:

- A description of what makes a good test (only test external behavior, not implementation details)
- Which modules will be tested
- Prior art for the tests (i.e. similar types of tests in the codebase)

## Out of Scope

A description of the things that are out of scope for this spec.

## Further Notes

Any further notes about the feature.

</spec-template>