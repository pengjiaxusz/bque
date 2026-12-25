---
name: repo-hygiene
description: >-
  One-shot repository hygiene patrol for ci:main-red failures and stale (>12h) branches, PRs, and issues. Use automatically whenever the user asks to tidy up or inspect branches/PRs/issues, check for forgotten or half-finished work, or investigate scheduled full-sweep red alerts; also callable by `/go` to gather structured hygiene context and resolve stalled items end-to-end.
---

# Repo Hygiene Patrol

Keep repositories free of forgotten branches, stalled PRs, unclosed engineering issues, and unaddressed `ci:main-red` sweep alerts using a single-shot batch scanner—never inspect items one by one manually.

## Step 1: Run the Batch Scanner (Mandatory)

Always start by running the bundled zero-dependency scanner once to capture the full snapshot:

```bash
# Current repository (default 12h staleness threshold)
node .agents/skills/repo-hygiene/scripts/repo-hygiene-scan.mjs

# Multi-repo sweep or JSON output for downstream automation / `/go`
node .agents/skills/repo-hygiene/scripts/repo-hygiene-scan.mjs --repos owner/repo1,owner/repo2 --stale-hours 12 --json
```

Built-in script filters (never override manually unless asked):
- **Default staleness window**: `12` hours (`--stale-hours 12`).
- **Excluded branches**: default branch, `prototype/*`, `research/*`, `archive/*`, `assets/*`, plus any extra prefixes in `.pengj-templates/hygiene.toml`.
- **Ignored issues**: unlabeled, unassigned pure user ideas/memos (zero comments, no linked PRs) and persistent status boards (`[Visual Status]`).

## Step 2: Act by Priority Bucket

| Bucket | Meaning | Default Mode (Standalone) | /go Mode (with `/go` or explicit auto-fix) |
| :--- | :--- | :--- | :--- |
| **P0: `ci:main-red`** | Default branch failed Scheduled Full Sweep (always urgent, ignores 12h threshold) | Surface immediately with suspect commit range & run URL; propose fix or invoke `/go` | Immediately invoke `/go` to diagnose, fix, verify via remote CI, merge to default branch, and close `ci:main-red` |
| **P1: Auto-Clean** | Stale >=12h branches already merged (`ahead=0`) or PR closed/merged; open issues whose linked PR is already merged; open Milestones with 0 open issues and >=1 closed issue | Delete merged/closed remote branches, close verified-done issues, and close completed Milestones (`gh-issue-ops.mjs close-milestone`) after a quick sanity check, or list for 1-click confirmation | Clean up deterministically (delete merged remote branches, verify & close forgotten issues with merged PR references, close completed Milestones) |
| **P2: Stalled WIP** | Open PRs (draft/failing/conflict/green-forgotten), unmerged orphan branches (`ahead>0`), or active engineering issues (`spec`/`ticket:*`/`bug`/assigned/`In progress`) untouched >=12h | Present compact table with status & recommended action; ask user how to proceed or offer `/go` | Hand off each actionable item to `/go`: merge green ready PRs, fix failing/conflicting PRs, resume or cleanly close stalled work |
| **P3: Needs Decision** | Unlabeled/unassigned stale issues with comments or handoff notes where intent is ambiguous | Ask the user concisely to decide (keep as idea / promote to ticket / close) | **Never guess or auto-close**—keep in final summary for human decision |
| **Ignored** | Excluded branches (`prototype/*`, `research/*`, etc.) and pure user ideas/status boards | Do not touch; mention count only as a one-line footer | Do not touch |

## Optional Per-Repo Config (`.pengj-templates/hygiene.toml`)

```toml
stale_hours = 12
exclude_branch_prefixes = ["prototype/", "research/", "archive/", "assets/"]
ignore_issue_title_prefixes = ["[Visual Status]"]
```

## Interop with `go`

- `go` may invoke `repo-hygiene-scan.mjs --json` directly during Phase 0 to build a complete, zero-polling hygiene backlog.
- When the user triggers `repo-hygiene` alongside `go` (or asks to "handle everything automatically"), treat `P0_ci_red`, `P1_auto_clean`, and `P2_stalled_wip` as autonomous execution targets while preserving `P3_needs_decision` and `ignored` untouched.