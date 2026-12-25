---
name: handoff
description: >-
  Auto-invocable PR-first session handoff workflow: trigger whenever the user says "handoff", "hand off", "pass to the next agent", or wants another agent to pick up the work. Stops subagents, releases devbox leases, commits/pushes pending changes to a Draft PR, posts a structured handoff comment on the PR or primary Issue, and outputs an ultra-short copy-pasteable baton-pass prompt.
argument-hint: "What will the next session focus on?"
---

# PR-First Session Handoff

Execute these 4 steps in order whenever handing off an active session so the next agent can resume with zero lost state:

1. **Stop Subagents & Release Hot Runner**:
   - Stop dispatching new subagents and settle/record any active subagents (do not leave orphaned background work).
   - Release any acquired remote hot runner (`devbox --run-id <ID> release --owner <owner>`) immediately to prevent lease leaks.

2. **Commit & Push Pending Code to a PR**:
   - Inspect all modified repositories and worktrees (`git status`).
   - Commit valid WIP or completed edits to the current feature branch (if currently on the default branch, create a `wip/<slug>` branch first) and `git push -u origin <branch>`.
   - If no PR exists for the branch yet, open a **Draft PR** (`gh pr create --draft`) so zero orphan local edits remain stranded.

3. **Post Structured Handoff Comment to the PR (or Primary Issue)**:
   - Post the handoff document as a comment on the active PR (or on the primary Issue if no code PR applies; fall back to `$TMPDIR` / `%TEMP%` only as a last resort when neither PR nor Issue exists).
   - Always use a single-quoted heredoc (`cat <<'EOF'`) when passing Markdown containing backticks to GitHub CLI so backticks are never expanded by the shell.
   - Include:
     - **Goal** (tailored to any user arguments for the next session)
     - **Completed & Commit SHAs** (plain-text `owner/repo#N` + short SHAs)
     - **Remaining TODOs & Exact Entry Points** (file paths, commands, or next wave)
     - **Key Decisions & Dead Ends Ruled Out** (link to existing Specs/ADRs/diffs instead of duplicating them)
     - **Suggested Skills** (exact skill names the next agent should invoke)
   - Redact all secrets, API keys, tokens, passwords, and PII.

4. **Output a 3–5 Line Copy-Pasteable Baton-Pass Prompt**:
   - End your reply with a concise 3–5 line prompt the user can copy-paste straight into the next agent, containing:
     - Plain-text repo/PR or Issue identifier (e.g., `owner/repo#123`, never Markdown link syntax that link rewriters can corrupt)
     - Handoff comment URL
     - One-sentence continuation goal
     - Suggested trigger command (e.g., `/go`)