# Subagent Orchestration & Bounded-Context Relay (Autopilot Reference)

## 1. Ultra-Thin Orchestrator Discipline

Long contexts degrade model focus. The **main orchestrator agent (Commander)** must stay razor-thin across the entire run:
- **Allowed in main context**: Compact state board (current tier/phase, ticket DAG status, fixed Worker Pool slot registry, pointer paths/URLs to specs, checkpoints, handoff notes, and PRs), batching-first aggregate scripts, concurrent dispatch/collection of waves, and answering Griller rounds.
- **Forbidden in main context**: Reading large source files (including to answer Griller), running verbose build/test logs, authoring production code, calling `gh` serially per ticket/PR, debugging multi-step failures, or manually resolving PR merge conflicts directly. Delegate all heavy work to fresh-context subagents.

## 2. Subagent Role Matrix

Always start each subagent in a **fresh context window** with pointer-based prompts (never paste whole files or long logs into the prompt):

| Role | Scope & Responsibility | Isolation |
| :--- | :--- | :--- |
| **Scout / Researcher** | Read repo rules, code paths, or primary external docs; output concise cited Markdown note | Read-only / temp note |
| **Griller** | Load `grilling` / `grill-with-docs` as a strict Staff Engineer; batch 3–5 sharpest unresolved decision questions per round (never one-by-one) to Commander via `send_message` (max 2–3 rounds to `GRILL_CONVERGED`) and emit the Grill Decision Record | Read-only fresh context |
| **QA Shard Inspector** | Execute 1 serial QA batch (out of 3–5 total) in an isolated worktree / verification environment; report structured defect evidence back to Commander for single draft `spec` accumulation | Isolated QA worktree / DAG |
| **Prototyper / Benchmarker** | Build throwaway spike or benchmark to settle multi-option tradeoffs; report quantitative data | Temp dir or `prototype/<slug>` branch |
| **Planner** | Author `wayfinder:map`, `to-spec`, `to-tickets`, `GLOSSARY.md`, and ADR updates | Main branch read + GitHub Issue ops |
| **Implementer** | Execute exactly **1 vertical ticket** (or 1 same-boundary bundled ticket / Tier-A change) using `tdd` with strict file boundaries; MUST `git fetch && git rebase` onto latest target tip before `git push` | Dedicated git worktree + branch |
| **Merger** | Merge completed ticket branch into integration branch, coordinate merge order, update Draft PR | Integration branch worktree |
| **Reviewer** | Independent `code-review` + Architecture Health Gate on full integration diff | Read-only on integration branch |
| **Fixer** | Address all Reviewer findings cleanly in one focused pass; MUST `git fetch && git rebase` before pushing | Integration branch worktree |
| **Downstream Propagator** | Sync/adapt/verify/merge **1 downstream repository** | Isolated repo clone/worktree |

## 3. Step-Budget Compression, Worker Pool & Forced Handoff Triggers

Never let a single subagent drag on until its context bloats, never exhaust subagent session quotas prematurely, and never burn Commander turn steps on serial housekeeping. Enforce **4 step-budget compression rules**, **tri-state checkpointing**, and **mid-flight forced handoff**:

- **Batching-First (Aggregate Scripts & Same-Turn Concurrency)**:
  - Bulk Spec + N ticket creation/linking/status updates and wave-level PR merge + `MERGED` verification + issue closure MUST be executed via **one single aggregate script** (with `set -e`), never serial per-item `gh` calls.
  - Dispatching a wave of subagents and calling `conversations:read` to collect a finished wave's outputs MUST happen concurrently in the same turn.
- **Fixed 4–5 Slot Worker Pool & Same-Role Reuse**:
  - Maintain a fixed pool of **4–5 reusable subagent slots** (e.g., `Griller/Reviewer` + `Worker-1..3/4`). When a wave completes, reuse finished slots via `send_message` to take the next wave's tickets, post-merge final verification, cleanup, CI monitoring, or Fixer passes—avoiding session-cap exhaustion and staggered polling waste (only spawn a fresh successor when a forced handoff trigger fires).
  - Keep QA sharding within **3–5 serial batches** and bundle same-crate / same-`giant_file_locks` / same-config-family micro-fixes into 1 ticket per `to-tickets`.
- **Mandatory Pre-Push Rebase & Main-Drift Conflict Relay**:
  - Every Implementer/Fixer subagent MUST run `git fetch && git rebase` onto the target branch's latest tip before `git push` / opening a PR, minimizing merge-drift conflicts up front.
  - If `main` still drifts during sequential PR merges and causes a conflict on a queued PR, Commander MUST send a follow-up message via `send_message` to the **owning Implementer/Fixer slot** to rebase onto latest `main`, re-verify green, and force-push. Commander must **never** check out code or manually resolve code conflicts in the main context.
- **Pre-sizing rule**: 1 subagent assignment = 1 atomic phase, OR 1 QA batch, OR 1 vertical (or same-boundary bundled) ticket, OR 1 downstream repo. Never bundle exploration + implementation + review + downstream propagation into one continuous prompt.
- **Mid-flight Forced Handoff triggers** (stop immediately, write handoff note, retire slot, spawn a fresh successor):
  1. **Retry Cap**: Fixing the same test/CI/build failure reaches **3 consecutive attempts** without converging.
  2. **Scope Expansion**: Mid-task discovery reveals an extra prefactor or larger refactor than originally budgeted.
  3. **Phase Shift / Log Saturation**: A subagent has accumulated heavy source/log inspection and is about to pivot into a different phase (e.g., deep diagnosis → large code rewrite).

## 4. Wave-Boundary External Checkpoint & Tri-State Watchdog Resume

When approaching soft step-budget limits (every 1–2 major stages or ~15–20 steps remaining):
1. **Stop launching new waves** and wait for all active subagents in the current wave to finish (`0` active background subagents required).
2. **Externalize the checkpoint** by posting a structured checkpoint comment on the primary Spec Issue (or agreed state file) containing:
   - Primary Spec `#N`, merged PRs, and closed tickets so far
   - Remaining pending tickets for the next wave (with blocking edges)
   - Reusable Worker Pool slot IDs/roles (`Griller/Reviewer`, `Worker-1..N`)
   - Exact first action to take upon resume
3. **Emit the bare sentinel** on the very last line of the turn (`AUTOPILOT_CONTINUE:<step_fingerprint>`, `AUTOPILOT_BLOCKED_HUMAN:<reason>`, or `AUTOPILOT_DONE`) with no surrounding punctuation or code fences. External watchdogs should enforce `MAX_AUTO_CONTINUES` and trip a circuit breaker if two consecutive `<step_fingerprint>` values are identical.

## 5. Standardized Handoff Artifact (Zero Repo Pollution)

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