---
name: to-tickets
description: >-
  Break a plan, spec, or the current conversation into a set of tracer-bullet tickets, each declaring its blocking edges, published to the configured tracker with verified sub-issue links, ticket:<type> labels, and Todo status.
disable-model-invocation: true
---

# To Tickets

Break a plan, spec, or conversation into a set of **tickets**: tracer-bullet vertical slices, each declaring the tickets that **block** it.

The issue tracker and label vocabulary should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

## Process

### 1. Gather context

Work from whatever is already in the conversation context. If the user passes a reference (a spec path, an issue number or URL) as an argument, fetch it and read its full body and comments.

### 2. Explore the codebase (optional)

If you have not already explored the codebase, do so to understand the current state of the code. Ticket titles and descriptions should use the project's domain glossary vocabulary, and respect ADRs in the area you're touching.

Look for opportunities to prefactor the code to make the implementation easier. "Make the change easy, then make the easy change."

### 3. Draft vertical slices

Break the work into **tracer bullet** tickets.

<vertical-slice-rules>

- Each slice cuts a narrow but COMPLETE path through every layer (schema, API, UI, tests): vertical, NOT a horizontal slice of one layer
- A completed slice is demoable or verifiable on its own
- Each slice is sized to fit in a single fresh context window
- Any prefactoring should be done first

</vertical-slice-rules>

**Same-Boundary Bundling (`go` mode)**: When running under `/go` (or multi-subagent parallel execution), if multiple small defects or edits live inside the **same crate**, share the **same `giant_file_locks` write lock**, or touch the **same configuration file family**—and their combined scope fits comfortably inside a single subagent context window—you MUST bundle them into **1 ticket**. Never split them into fragmented micro-tickets that multiply orchestrator wakeups, PR rebases, and merge step overhead.

**Right-Sized Parallelism for Multi-Agent Execution**: Balance bundling against concurrency—when a spec spans distinct modules or file-disjoint seams that can each be verified independently, fan them out into parallel same-layer tickets wired with exact native `blocked_by` edges so multi-agent orchestrators (such as `/go` or `/bus`) can maximize real throughput. Keep ticket counts faithful to the task's natural dependency topology: never serialize genuinely independent tracks, and never artificially shred a single coupled change into high-conflict fragments just to inflate parallelism.

**Doc-Closure Bundling Rule**: Pure documentation-closure work—such as drafting/superseding ADRs or syncing `GLOSSARY.md` terms—**defaults to being folded into the final implementation ticket** rather than split into a standalone docs-only ticket (split it out only when the documentation scope is substantial or independent of the code implementation cycle).

Give each ticket its **blocking edges**: the other tickets that must complete before it can start. A ticket with no blockers can start immediately.

**Title convention**: every ticket MUST use `<type>(<scope>): [i/N] <end-to-end behavior>` where `<type>` is one of `feat`, `fix`, `refactor`, `perf`, `test`, `docs`, `chore` and `<scope>` is a concise lower-case module name (follow `.pengj-templates/gate.toml` `commit.scopes` only if the project explicitly pins a whitelist). Never leak internal grilling question numbers (e.g., `Q1, Q2`) into titles.

**Scope Lock, coarse-grained Milestones, and `Drafting` initial state (Projects V2)**:
- **Scope Lock annotation**: Every ticket intended for concurrent dispatch must declare a `Scope Lock` (via the GitHub Projects V2 `Scope Lock` field or a `Scope Lock: <module/dir>` line in the body) identifying the smallest write boundary it touches (for example `crates/core` or `crates/cli, crates/gate`). Sibling tickets targeting disjoint scopes can run in parallel via `gh-issue-ops.mjs frontier --status Frozen --disjoint-scopes --max <N> --json`; overlapping or nested scopes are automatically serialized.
- **Coarse-grained Milestone ownership**: Group tickets into coarse-grained Milestones (typically 3–5 Milestones per major initiative) using `gh-issue-ops.mjs milestone-create` and `set-milestone`, and annotate `Work Type` (`Feature` / `Debt-Refactor` / `Meta-CI` / `Spike`) so `milestone-progress --json` tracks 80/20 feature-to-maintenance capacity ratios.
- **`Drafting` initial state & Freeze Buffer**: When a GitHub Project V2 board is enabled, newly created tickets start in **`Drafting`** (`project-link --status Drafting`) rather than directly entering execution. Only after acceptance criteria and `Scope Lock` are verified should a ticket be promoted via `gh-issue-ops.mjs freeze <issue>` (`Drafting → Frozen`), after which implementers claim it via `claim <issue>` (`Frozen → In Progress`).

**Wide refactors are the exception to vertical slicing.** A **wide refactor** is one mechanical change (rename a column, retype a shared symbol) whose **blast radius** fans across the whole codebase, so a single edit breaks thousands of call sites at once and no vertical slice can land green. Don't force it into a tracer bullet; sequence it as **expand–contract**. First expand: add the new form beside the old so nothing breaks. Then migrate the call sites over in batches sized by blast radius (per package, per directory), each batch its own ticket blocked by the expand, keeping CI green batch to batch because the old form still exists. Finally contract: delete the old form once no caller remains, in a ticket blocked by every migrate batch. When even the batches can't stay green alone, keep the sequence but let them share an integration branch that all block a final integrate-and-verify ticket; green is promised only there.

### 4. Quiz the user (or Reverse Check-in under `/go`)

Present the proposed breakdown as a numbered list. Under an autonomous top-level orchestrator such as `/go`, do **not** skip this confirmation—redirect it as a **Reverse Check-in** to the main orchestrator (Commander) (when `Planner` runs `/to-spec` + `/to-tickets` together, combine testing seams, 7-section Spec skeleton, and this breakdown—including same-boundary bundling rationale—into **one single-batch Reverse Check-in** before publishing). For each ticket, show:

- **Title**: `<type>(<scope>): [i/N] <short descriptive name>`
- **Label**: `ticket:<type>`
- **Blocked by**: which other tickets (if any) must complete first
- **What it delivers**: the end-to-end behaviour this ticket makes work

Ask the user (or submit to Commander for approval):

- Does the granularity feel right? (too coarse / too fine)
- Are the blocking edges correct: does each ticket only depend on tickets that genuinely gate it?
- Should any tickets be merged or split further?

Iterate until the user (or Commander under `/go`) approves the breakdown.

### 5. Publish the tickets to the configured tracker

Publish the approved tickets. **How** depends on the tracker `/setup-matt-pocock-skills` configured; the tickets are the same either way, only the shape of the blocking edges changes:

- **Local files** → write one file per ticket under `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01` in dependency order (blockers first). Each file's "Blocked by" lists the numbers/titles it depends on. Use the per-ticket file template below: one ticket per file, never a single combined file.
- **GitHub issue tracker** → publish one issue per ticket in dependency order (blockers first), preferably via `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs create-issue --title "..." --body-file <path> --labels ticket:<type> --sub-ticket` (runs zero-network local fail-fast preflight verifying `[i/N]`, `## Parent`, `## What to build`, `## Acceptance criteria`, ≥1 `- [ ]`/`- [x]` item, and zero concrete source file paths before calling GitHub APIs), then **deterministically** wire labels, parent-child links, blocking edges, and native status using `gh-issue-ops.mjs`:
  1. Attach `ticket:<type>` via `ensure-labels --issue <child> --labels ticket:<type>` (do **NOT** apply `ready-for-agent` or GitHub default noise labels like `enhancement`/`documentation`).
  2. If the source is a parent spec issue, link every ticket with `link-sub-issue --parent <spec> --child <child>` (which also auto-inherits the parent spec's Milestone when present; if a single spec spans multiple waves, pass explicit `--milestone "<Wave>"` per ticket on `create-issue` or `set-milestone`). Read-back verification is mandatory; **never silently degrade** to text `Part of #N`.
  3. Wire every blocking edge with `link-blocked-by --child <child> --blocker <b1,b2>`. Read-back verification is mandatory; **never silently degrade** to text-only `## Blocked by`.
  4. After all tickets are created and linked, transition the **parent spec and all tickets** to `Todo` via `set-status --issue <spec,t1,t2,...> --status "Todo"`. **Never** bulk-set tickets to `In progress`.
  5. Run `verify-spec --spec <spec>` to confirm 100% integrity: 7-section Spec + numbered user stories, non-empty sub-tickets for non-`Backlog` specs, `[i/N]` index & denominator `N` matching actual sub-ticket count, 3-section ticket body with `- [ ]`/`- [x]` items, zero concrete source file paths, native links, Milestone completeness (when the parent spec has a Milestone), labels, and `Todo` status.

Work the **frontier**: run `gh-issue-ops.mjs frontier --spec <spec>` (or `--milestone "<Wave>"`) to fetch every ticket whose blockers are all done (`blocked_by == 0`). For a purely linear chain that means top to bottom.

Do NOT close the parent issue or overwrite its body.

<local-ticket-template>

# <NN>: <Ticket title>

**What to build:** the end-to-end behaviour this ticket makes work, from the user's perspective, not a layer-by-layer implementation list.

**Blocked by:** the numbers/titles of the tickets that gate this one, or "None (can start immediately)".

**Status:** Todo

- [ ] Acceptance criterion 1
- [ ] Acceptance criterion 2

</local-ticket-template>

<issue-template>

## Parent

A reference to the parent issue on the tracker (if the source was an existing issue, otherwise omit this section).

## What to build

The end-to-end behaviour this ticket makes work, from the user's perspective, not layer-by-layer implementation.

## Acceptance criteria

- [ ] Criterion 1
- [ ] Criterion 2

</issue-template>

In either form, avoid specific file paths or code snippets: they go stale fast. Exception: if a prototype produced a snippet that encodes a decision more precisely than prose can (state machine, reducer, schema, type shape), inline it and note briefly that it came from a prototype. Trim to the decision-rich parts, not a working demo, just the important bits.