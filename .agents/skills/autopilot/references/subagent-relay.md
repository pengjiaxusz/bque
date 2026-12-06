# Subagent Orchestration & Bounded-Context Relay (Autopilot Reference)

## 1. Ultra-Thin Orchestrator Discipline

Long contexts degrade model focus. The **main orchestrator agent** must stay razor-thin across the entire run:
- **Allowed in main context**: Compact state board (current tier/phase, ticket DAG status, active subagent IDs, pointer paths/URLs to specs, handoff notes, and PRs) plus dispatching/collecting subagents.
- **Forbidden in main context**: Reading large source files, running verbose build/test logs, authoring production code, or debugging multi-step failures directly. Delegate all heavy work to fresh-context subagents.

## 2. Subagent Role Matrix

Always start each subagent in a **fresh context window** with pointer-based prompts (never paste whole files or long logs into the prompt):

| Role | Scope & Responsibility | Isolation |
| :--- | :--- | :--- |
| **Scout / Researcher** | Read repo rules, code paths, or primary external docs; output concise cited Markdown note | Read-only / temp note |
| **Prototyper / Benchmarker** | Build throwaway spike or benchmark to settle multi-option tradeoffs; report quantitative data | Temp dir or `prototype/<slug>` branch |
| **Planner** | Author `wayfinder:map`, `to-spec`, `to-tickets`, `GLOSSARY.md`, and ADR updates | Main branch read + GitHub Issue ops |
| **Implementer** | Execute exactly **1 vertical ticket** (or 1 Tier-A change) using `tdd` | Dedicated git worktree + branch |
| **Merger** | Merge completed ticket branch into integration branch, resolve conflicts, update Draft PR | Integration branch worktree |
| **Reviewer** | Independent `code-review` + Architecture Health Gate on full integration diff | Read-only on integration branch |
| **Fixer** | Address all Reviewer findings cleanly in one focused pass | Integration branch worktree |
| **Downstream Propagator** | Sync/adapt/verify/merge **1 downstream repository** | Isolated repo clone/worktree |

## 3. Hard Context Budget & Forced Handoff Triggers

Never let a single subagent drag on until its context bloats. Enforce **pre-sizing**, **quota planning**, and **mid-flight forced handoff**:

- **Pre-sizing rule**: 1 subagent = 1 atomic phase, OR 1 vertical ticket, OR 1 downstream repo. Never bundle exploration + implementation + review + downstream propagation into the same subagent.
- **Quota planning & batching strategy**: Batch same-phase, same-domain read-only reconnaissance or closely related minor fixes into shared subagent dispatches instead of spending separate slots on trivial items, reserving ample subagent quota for late-stage independent code review, remote CI verification, and merge-conflict resolution (without hardcoding any host-specific numeric cap).
- **Mid-flight Forced Handoff triggers** (stop immediately, write handoff note, terminate subagent, spawn a fresh successor):
  1. **Retry Cap**: Fixing the same test/CI/build failure reaches **3 consecutive attempts** without converging.
  2. **Scope Expansion**: Mid-task discovery reveals an extra prefactor or larger refactor than originally budgeted.
  3. **Phase Shift / Log Saturation**: A subagent has accumulated heavy source/log inspection and is about to pivot into a different phase (e.g., deep diagnosis → large code rewrite).

## 4. Standardized Handoff Artifact (Zero Repo Pollution)

Write handoff notes to the OS temp directory (`$TMPDIR` or `/tmp` on Linux/macOS; `%TEMP%` on Windows)—**never** inside the tracked repository workspace—and strip all secrets/tokens.

```markdown
# Handoff: <task / ticket / repo name>

## Pointer State
- Repo & Branch: `<org/repo>` @ `<branch>` (HEAD `<sha>`)
- Issue / PR: `<URL>`
- Related Specs / Notes: `<file paths or URLs>`

## Verified Facts (Do Not Re-Discover)
- <concise verified fact + file/URL pointer>

## Completed
- <exact completed items / commits>

## Dead Ends Already Ruled Out
- <failed approach + exact error reason so successor does not repeat it>

## Remaining Checklist (For Next Subagent)
- [ ] <exact next step>

## Suggested Skills for Successor
- `<skill-1>`, `<skill-2>`
```

The main orchestrator passes **only the handoff file path** plus the concise goal to the newly spawned successor subagent.