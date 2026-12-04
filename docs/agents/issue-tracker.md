# Issue tracker: GitHub

Issues and specs for this repo live as GitHub issues. Use the `gh` CLI and the deterministic helper script `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs` for all structured operations.

## Conventions

- **Create an issue**: `gh issue create --title "..." --body "..."`. Use a heredoc for multi-line bodies.
- **Read an issue**: `gh issue view <number> --json number,title,body,labels,comments`.
- **List issues**: `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'` with appropriate `--label` and `--state` filters.
- **Unified title convention**:
  - Spec: `spec(<scope>): <concise title>` (optionally append `(ADR-XXXX)`), labeled `spec`.
  - Standalone / Tier-A issue (no sub-tickets): `<type>(<scope>): <concise title>` (`<type>` in `feat|fix|refactor|test|docs|chore`), labeled `ticket:<type>` (or `fix(<scope>): <concise title>` with label `bug`).
  - Sub-ticket under a spec: `<type>(<scope>): [i/N] <end-to-end behavior>` (`<type>` in `feat|fix|refactor|test|docs|chore`), labeled `ticket:<type>`. Never leak internal grilling question numbers (e.g., `Q1, Q2`) into titles.
  - **In-place normalization of existing idea issues**: whenever work starts from an existing rough idea issue (whether promoted to a spec or executed as a standalone Tier-A issue), update that issue **in place** (`gh issue edit <n> --title ... --body ...`) with a compliant title, structured body (Goal / Acceptance Criteria / Scope) preserving the raw original text under `## Original Idea`, managed labels, and native Status—never create a duplicate issue and never leave raw idea titles/bodies unnormalized.
- **Managed labels & pruning**: run `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs sync-labels --prune-defaults` during repo setup to create `spec`, `ticket:feat|fix|refactor|test|docs|chore`, `wayfinder:map|research|prototype|grilling|task`, `bug`, and exception triage labels (`ready-for-human`, `needs-info`, `needs-triage`), while pruning noisy GitHub defaults (`enhancement`, `documentation`, `duplicate`, `invalid`, `question`, `good first issue`, `help wanted`, `accessibility`, `wontfix`, `ready-for-agent`) and strictly preserving `autorelease:*`.
- **Apply labels idempotently**: `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs ensure-labels --issue <number> --labels <a,b>`.
- **Make an issue a sub-issue of a parent (verified)**: `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs link-sub-issue --parent <parent> --child <child>`. Resolves the numeric database ID `.id`, calls the native sub-issues API, and reads back `parent_issue_url`. **Never silently fall back** to text-only `Part of #<parent>`.
- **Blocking (verified)**: `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs link-blocked-by --child <child> --blocker <b1,b2>`. Calls the native dependencies API and reads back GraphQL `blockedBy`. **Never silently fall back** to text-only `Blocked by`. A ticket is unblocked when every blocker is closed.
- **Native Issue Status lifecycle**: use `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs set-status --issue <n1,n2> --status "<Status>"`:
  - `to-spec` published: `Backlog`
  - `to-tickets` completed: `Todo` (parent spec and all tickets; never bulk-set `In progress`)
  - `implement-spec` implementer starts a frontier ticket: `In progress` (that ticket + parent spec on first start)
  - `implement-spec` enters `code-review` / PR Ready for Review: `In review` (parent spec + completed tickets)
  - Merged / closed: `Done`
- **Verify a single issue (hard gate)**: `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs verify-issue --issue <n> [--expect-status "<Status>"]` (checks title format vs. primary managed label, forbids `Q1`/`Q2` leakage, rejects deprecated noise labels, requires non-empty body and native Status).
- **Verify a spec and its sub-issues**: `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs verify-spec --spec <spec>` (reuses single-issue validation across the spec and every sub-ticket).
- **Count open blockers**: `gh api repos/<owner>/<repo>/issues/<n> --jq .issue_dependencies_summary.blocked_by` (open blockers only; 0 means startable).
- **Comment on an issue**: `gh issue comment <number> --body "..."`
- **Close**: post the explanation with `gh issue comment <number> --body "..."`, then `gh issue close <number>`. On an already-closed issue, `gh issue close --comment` drops the comment and still exits 0.

Infer the repo from `git remote -v`; `gh` does this automatically when run inside a clone.

File issues only into the user's own repo. Never file into `mattpocock/skills` (the repo these skills come from) unless the user owns it. In a fork, `gh` can default to the upstream parent, so before the first `gh issue create` of a session, check the target with `gh repo view --json nameWithOwner` and confirm it with the user if it is not their repo.

## Pull requests as a triage surface

**PRs as a request surface: no.** _(Set to `yes` if this repo treats external PRs as feature requests; `/triage` reads this flag.)_

When set to `yes`, PRs run through the same labels and states as issues, using the `gh pr` equivalents:

- **Read a PR**: `gh pr view <number>`, then `gh pr view <number> --comments` (off a TTY, `--comments` prints only the comments, not the body), and `gh pr diff <number>` for the diff.
- **List external PRs for triage**: `gh api --paginate 'repos/{owner}/{repo}/pulls?state=open' --jq '.[] | select(.author_association | IN("OWNER","MEMBER","COLLABORATOR") | not) | {number, title, author: .user.login, author_association, labels: [.labels[].name]}'`.
- **Comment / label / close**: `gh pr comment`, `gh pr edit --add-label`/`--remove-label`, `gh pr close`.

GitHub shares one number space across issues and PRs, so a bare `#42` may be either: resolve with `gh pr view 42` and fall back to `gh issue view 42`.

## When a skill says "publish to the issue tracker"

Create or update a GitHub issue following the conventions above.

## When a skill says "fetch the relevant ticket"

Read it as in **Read an issue** above.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a single issue with **child** issues as tickets.

- **Map**: a single issue labelled `wayfinder:map`, holding the Notes / Decisions-so-far / Fog body.
- **Child ticket**: an issue linked to the map via `gh-issue-ops.mjs link-sub-issue --parent <map> --child <child>`. Labels: `wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`). Once claimed, the ticket is assigned to the driving dev.
- **Blocking**: use `gh-issue-ops.mjs link-blocked-by`.
- **Frontier query**: list the map's open children, drop any with an open blocker (`issue_dependencies_summary.blocked_by > 0`) or an assignee; first in map order wins.
- **Claim**: `gh issue edit <n> --add-assignee @me`, the session's first write.
- **Resolve**: `gh issue comment <n> --body "<answer>"`, then `gh issue close <n>`, then append a context pointer (gist + link) to the map's Decisions-so-far.

