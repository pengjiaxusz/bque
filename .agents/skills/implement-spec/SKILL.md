---
name: implement-spec
description: >-
  Implement the result of /to-spec and /to-tickets in code with strict native Issue Status transitions (Todo -> In progress -> In review).
disable-model-invocation: true
---

You have been provided a spec. This spec should have tickets associated with it, describing how to implement the spec.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

The goal is the entire spec implemented on a single **integration branch**, with every ticket resolved the way the issue tracker closes work.

The tickets are not a list of steps. They are a **task graph** with blocking relationships between them. This means there is always a **frontier** of tickets which are ready to be grabbed.

Start every subagent with a fresh context window (manual standalone invocations spawn a fresh subagent per ticket; under a top-level orchestrator such as `/go`, this may be overridden by a bounded same-role Worker Pool subject to its aging ceilings and no-reuse role list).

Communication to and from subagents should be sparse. Communicate primarily through **context pointers**: to the spec, tickets, research notes, and previous commits. Don't duplicate information already available via pointers.

**Implementer subagents** should be run in the background where possible for maximum concurrency.

## Steps

1. Read the spec and tickets to understand the task graph. On GitHub, run `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs verify-spec --spec <spec>` first to verify sub-issue and blocking-edge integrity.

2. (optional) Use an **exploration subagent** to conduct any exploration required by the tickets - relevant codebase files or external documentation. Ensure the exploration subagent can save files - it should save its markdown notes in a directory outside the repo, accessible by all future subagents. This lets **implementer subagents** focus on implementation rather than exploration.

3. Create the integration branch. If the issue tracker closes work through PRs, or the user asks for one, open a draft PR after the first merge in step 5 (a branch with no commits ahead of main can't open one), marked as closing the spec and tickets. Whenever the PR's changes match `.github/visual-manifest.toml` `ui_paths`, include the native `user-attachments` media link or `[skip-visual: <reason>]` directly in the initial PR body (instead of waiting until pre-merge).

4. Use a fresh **implementer subagent** for each frontier ticket, each in its own worktree on its own branch.
   - **Strict WIP status (GitHub)**: immediately before dispatching an implementer subagent for a ticket, flip **that specific ticket** (and the parent spec when the very first ticket starts) to `In progress` via `gh-issue-ops.mjs set-status --issue <ticket> --status "In progress"`. Never bulk-set blocked or queued tickets to `In progress`.
   - Each implementer subagent:
     - confirms its worktree is based on the integration branch before starting, and resets onto it if not;
     - writes clean code and unit tests (placing new unit tests in L1/L2 sub-crates when feasible to avoid mega root-crate link timeouts). When running in concurrent multi-subagent batch mode (e.g. under `/go` or in a cloud No-Build sandbox), **do NOT acquire remote devbox runners or run builds/tests per implementer**—complete code + tests + local zero-compile checks and hand off for unified post-merge verification (`Verifier ↔ Fixer` loop); in single-ticket local-build mode, follow `tdd`;
     - **Upstream migration ledger & downstream watermark compliance**: when modifying public APIs, introducing a new subsystem, or touching files matching `[migration].watch_paths` in `.pengj-templates/gate.toml`, author a sharded entry under `docs/migrations/YYYY-MM-DD-<slug>.md` (following `dependency-migrate` frontmatter rules and verified via `migration-ledger.mjs lint`) or record an explicit `[skip-migration: <concrete reason>]` in the commit/PR body; if `.pengj-templates/migrations.toml` shows `current_ref != last_migrated_ref`, invoke `dependency-migrate` silently and advance the watermark before reporting done;
     - merges the integration branch tip into its own branch before reporting done.

5. Once an **implementer subagent** completes, merge its work to the integration branch with a **merger subagent**.

6. If this changes the **frontier** of available tickets, kick off more **implementer subagents** (flipping each newly started ticket to `In progress`) to maintain maximum concurrency.

7. Once all tickets are complete on the integration branch, transition the **parent spec and all completed tickets** to `In review` via `gh-issue-ops.mjs set-status --issue <spec,t1,t2,...> --status "In review"`, then call the Skill tool with `code-review` on the integration branch. Fix all issues raised by the code review in a single fresh **implementer subagent**. Confirm upstream `docs/migrations/YYYY-MM-DD-<slug>.md` entries (or `[skip-migration: <reason>]`) and downstream `.pengj-templates/migrations.toml` watermarks pass `gate check-migration`; whenever the PR advances a git submodule pointer, run the host's full `--lib` regression suite during `FinalVerify` before marking Ready for Review.

8. If a draft PR exists, mark it **Ready for Review** (keeping spec and tickets in `In review` until merge closes them as `Done`). Otherwise, resolve each ticket the way the issue tracker closes work, and report the integration branch.

9. Clean up all **implementer subagent** worktrees.