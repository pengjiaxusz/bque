# Issue Tracker: GitHub

Issues and specs for this repository live in GitHub Issues (`pengjiaxusz/bque`), accessed via the `gh` CLI.

## Conventions

- **Create an issue**: `gh issue create --title "..." --body "..."` (use a heredoc for multi-line bodies).
- **Read an issue**: `gh issue view <number> --json number,title,body,labels,comments`.
- **List issues**: `gh issue list --state open --json number,title,body,labels,comments`, filtering with `--label` / `--state` as needed.
- **Title conventions**:
  - Spec: `spec(<scope>): <concise title>` (optionally suffixed with `(ADR-XXXX)`).
  - Ticket: `<type>(<scope>): [i/N] <end-to-end behavior title>` (`<type>` in `feat|fix|refactor|test|docs|chore`).
  - When promoting an existing idea issue into a spec, update it in place rather than opening a duplicate issue.
- **Comment on an issue**: `gh issue comment <number> --body "..."`.
- **Close an issue**: post a closing summary via `gh issue comment <number> --body "..."` first, then run `gh issue close <number>`.

Repository identity is inferred from `git remote -v`. Always verify `gh repo view --json nameWithOwner` before the first `gh issue create` in a session.

## Pull Requests as a Request Surface

**PRs as a request surface: no.** _(Change to `yes` if external PRs should be triaged as feature requests.)_
