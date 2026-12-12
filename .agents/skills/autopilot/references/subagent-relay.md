# Subagent Orchestration & Bounded-Context Relay (Autopilot Reference)

## 1. Ultra-Thin Orchestrator Discipline

Long contexts degrade model focus. The **main orchestrator agent (Commander)** must stay razor-thin across the entire run:
- **Allowed in main context**: Compact state board (current tier/phase, ticket DAG status, fixed Worker Pool slot registry, pointer paths/URLs to specs, checkpoints, handoff notes, and PRs), pointer-only subagent dispatch (passing **only target `SKILL.md` path(s) and context pointers**), wave-level aggregate merge/verify scripts, concurrent dispatch/collection of waves, answering Griller rounds, and approving Planner Reverse Check-ins.
- **Forbidden in main context**: Reading large source files (including to answer Griller), running verbose build/test logs, authoring production code, drafting `wayfinder:map`/Specs/Tickets directly in main context, paraphrasing or reciting skill instructions in dispatch prompts, calling `gh` serially per ticket/PR, debugging multi-step failures, or manually resolving PR merge conflicts directly. Delegate all heavy and planning work to fresh-context subagents.

## 2. Subagent Role Matrix & Reverse Check-in Protocol

Always start each subagent in a **fresh context window** with **pointer-only prompts** (target `SKILL.md` path(s) + file/Issue/PR/SHA pointers—never paste whole files, long logs, or paraphrased skill instructions). Every subagent MUST read its target `SKILL.md` in full on step 1:

- **Planning / Decision Skills (`wayfinder:map`, `to-spec`, `to-tickets`)**: Redirect human confirmation gates into a **Reverse Check-in** to Commander. When `Planner` combines `to-spec` + `to-tickets`, it sends **one single-batch Reverse Check-in** (testing seams + 7-section Spec skeleton + proposed ticket breakdown with titles, labels, blocking edges, and same-boundary bundling) and publishes only after Commander approves.
- **Execution Skills (`implement-spec`, `tdd`, `code-review`, `qa-accept`, etc.)**: Read the target `SKILL.md` in full on step 1 and run autonomously; send a Reverse Check-in to Commander **only** when hitting an unresolved boundary or ambiguity.

| Role | Scope & Responsibility | Isolation |
| :--- | :--- | :--- |
| **Scout / Researcher** | Read repo rules, code paths, or primary external docs; output concise cited Markdown note | Read-only / temp note |
| **Griller** | Self-read `grilling` / `grill-with-docs` as a strict Staff Engineer; batch 3–5 sharpest unresolved decision questions per round (never one-by-one) to Commander via `send_message` (max 2–3 rounds to `GRILL_CONVERGED`) and emit the Grill Decision Record | Read-only fresh context (never shared with `Planner`) |
| **Evaluator** | Autonomously evaluate discovered follow-up suggestions and whether conflicting ADRs should be superseded/amended; classify each item as Adopt-Now, Reject, or Truly-Massive-Human-Facing (core-positioning-changing only) | Read-only fresh context |
| **QA Shard Inspector** | Self-read `qa-accept` and execute 1 serial QA batch (out of 3–5 total) in an isolated worktree / verification environment; report structured defect evidence back to Commander for single `--draft` `spec` accumulation | Isolated QA worktree / DAG |
| **Prototyper / Benchmarker** | Build throwaway spike or benchmark to settle multi-option tradeoffs; report quantitative data | Temp dir or `prototype/<slug>` branch |
| **Planner** | Self-read `wayfinder` / `to-spec` / `to-tickets`; send **one single-batch Reverse Check-in** to Commander (seams + 7-section Spec skeleton + ticket table); upon approval publish via one aggregate script (`gh-issue-ops.mjs create-issue` preflight, native links, `verify-spec`) and update `GLOSSARY.md` / ADRs | Fresh context strictly isolated from `Griller` + GitHub Issue ops |
| **Implementer** | Self-read target skills (`implement-spec`, `tdd`, `git-workflow`, `pr`) and execute **1 vertical ticket** (or 1 same-boundary bundled ticket / Tier-A change) with strict file boundaries; MUST `git fetch && git rebase` onto latest target tip before `git push` | Dedicated git worktree + branch |
| **Merger** | Merge completed ticket branch into integration branch, coordinate merge order, update Draft PR | Integration branch worktree |
| **Reviewer** | Self-read `code-review`; run independent review + Architecture Health Gate on full integration diff | Read-only on integration branch |
| **Fixer** | Address all Reviewer findings cleanly in one focused pass; MUST `git fetch && git rebase` before pushing | Integration branch worktree |
| **Downstream Propagator** | Sync/adapt/verify/merge **1 downstream repository** | Isolated repo clone/worktree |

## 3. Step-Budget Compression, Worker Pool, Slot Isolation & Forced Handoff Triggers

Never let a single subagent drag on until its context bloats, never exhaust subagent session quotas prematurely, never contaminate cross-skill reasoning by reusing slots across roles, and never burn Commander turn steps on serial housekeeping. Enforce **4 step-budget compression rules**, **cross-skill slot isolation**, **bi-state checkpointing**, and **mid-flight forced handoff**:

- **Batching-First (Aggregate Scripts & Same-Turn Concurrency)**:
  - `Planner`'s approved Spec + N ticket creation/linking/status/`verify-spec` pass and Commander's wave-level PR merge + `MERGED` verification + issue closure MUST be executed via **one single aggregate script** (with `set -e`), never serial per-item `gh` calls.
  - Dispatching a wave of subagents and calling `conversations:read` to collect a finished wave's outputs MUST happen concurrently in the same turn.
- **Fixed 4–5 Slot Worker Pool & Cross-Skill Slot Isolation**:
  - **Cross-Skill Slot Isolation (Hard Rule)**: Cross-skill roles—especially **`Griller` and `Planner`**—MUST **NEVER** share or reuse the same context slot. Always spawn `Planner` in a fresh context so adversarial debate history cannot bias spec/ticket structure.
  - **Same-Role Wave Reuse**: Maintain a fixed pool of **4–5 reusable execution slots** (e.g., `Worker-1..4`). When a wave completes, reuse finished **same-role** slots via `send_message` to take the next wave's tickets, post-merge final verification, cleanup, CI monitoring, or Fixer passes—avoiding session-cap exhaustion and staggered polling waste (only spawn a fresh successor when a forced handoff trigger fires).
  - Keep QA sharding within **3–5 serial batches** and bundle same-crate / same-`giant_file_locks` / same-config-family micro-fixes into 1 ticket per `to-tickets`.
- **Mandatory Pre-Push Rebase & Main-Drift Conflict Relay**:
  - Every Implementer/Fixer subagent MUST run `git fetch && git rebase` onto the target branch's latest tip before `git push` / opening a PR, minimizing merge-drift conflicts up front.
  - If `main` still drifts during sequential PR merges and causes a conflict on a queued PR, Commander MUST send a follow-up message via `send_message` to the **owning Implementer/Fixer slot** to rebase onto latest `main`, re-verify green, and force-push. Commander must **never** check out code or manually resolve code conflicts in the main context.
- **Pre-sizing rule**: 1 subagent assignment = 1 atomic phase, OR 1 QA batch, OR 1 vertical (or same-boundary bundled) ticket, OR 1 downstream repo. Never bundle exploration + implementation + review + downstream propagation into one continuous prompt.
- **Mid-flight Forced Handoff triggers** (stop immediately, write handoff note, retire slot, spawn a fresh successor):
  1. **Retry Cap**: Fixing the same test/CI/build failure reaches **3 consecutive attempts** without converging.
  2. **Scope Expansion**: Mid-task discovery reveals an extra prefactor or larger refactor than originally budgeted.
  3. **Phase Shift / Log Saturation**: A subagent has accumulated heavy source/log inspection and is about to pivot into a different phase (e.g., deep diagnosis → large code rewrite).

## 4. Wave-Boundary External Checkpoint & Bi-State Watchdog Resume

When approaching soft step-budget limits (every 1–2 major stages or ~15–20 steps remaining):
1. **Stop launching new waves** and wait for all active subagents in the current wave to finish (`0` active background subagents required).
2. **Externalize the checkpoint** by posting a structured checkpoint comment on the primary Spec Issue (or agreed state file) containing:
   - Primary Spec `#N`, merged PRs, and closed tickets so far
   - Remaining pending tickets for the next wave (with blocking edges)
   - Reusable Worker Pool slot IDs/roles (`Worker-1..N`; never list `Griller` as reusable for `Planner`)
   - Exact first action to take upon resume
3. **Emit the bare bi-state sentinel** on the very last line of the turn (`AUTOPILOT_CONTINUE:<step_fingerprint>` when any PR/defect/wave remains, or `AUTOPILOT_DONE` only when 100% merged and verified) with no surrounding punctuation, bolding, or code fences. **Never** emit `AUTOPILOT_BLOCKED_HUMAN`, **never** omit the sentinel, and **never** end with human handoff prompts like *"If you'd like me to proceed..."*. External watchdogs automatically continue after a cooldown on `AUTOPILOT_CONTINUE` and automatically stop refresh + continuation upon `AUTOPILOT_DONE`.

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

The main orchestrator passes **only the handoff file path**, target `SKILL.md` path(s), and the concise goal to the newly spawned successor subagent.