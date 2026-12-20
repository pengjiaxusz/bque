# Subagent Orchestration & Bounded-Context Relay (Go Reference)

## 1. Ultra-Thin Orchestrator Discipline

Long contexts degrade model focus. The **main orchestrator agent (Commander)** must stay razor-thin across the entire run:
- **Allowed in main context**: Compact state board (current tier/phase, ticket DAG status, fixed Worker Pool slot registry, pointer paths/URLs to specs, checkpoints, handoff notes, and PRs), pointer-only subagent dispatch (passing **only target `SKILL.md` path(s) and context pointers**), wave-level aggregate merge/verify scripts, concurrent dispatch/collection of waves, answering Griller rounds, and approving Planner Reverse Check-ins.
- **Forbidden in main context**: Reading large source files (including to answer Griller), running verbose build/test logs, diagnosing compiler errors, editing tests, running multi-round remote build/test loops, authoring production code, drafting `wayfinder:map`/Specs/Tickets directly in main context, paraphrasing or reciting skill instructions in dispatch prompts, calling `gh` serially per ticket/PR, debugging multi-step failures, or manually resolving PR merge conflicts directly. Delegate all heavy, verification, and planning work to short-lived fresh-context subagents.
- **Subagent -> Commander Concise Receipt Mandate & 5-State Protocol (Bidirectional Thinness)**:
  - **Hard <= 15-Line Ceiling**: Except for the **only two structured dialogue exemptions**—(1) `Planner`'s single-batch Reverse Check-in (testing seams + 7-section Spec skeleton + proposed ticket table) and (2) `Griller`'s adversarial grill rounds (3–5 sharp questions + code evidence + recommended options)—every subagent's final message returned to Commander MUST be **strictly <= 15 lines** (compact bullets or table).
  - **Externalize Detailed Artifacts**: Full troubleshooting logs, evaluation reports, review checklists, and diff analyses from `Scout`/`Researcher`, `Evaluator`, `QA Shard Inspector`, `Prototyper`, `Reviewer`, `Implementer`, `Merger`, `Fixer`, and `Downstream Propagator` MUST be written to `~/.cache/autopilot/<run-slug>/` (`%LOCALAPPDATA%\autopilot\<run-slug>\` on Windows; cross-turn persistent, zero repo pollution) or posted as PR/Issue comments; the final message to Commander keeps only the structured receipt and path/URL pointers.
  - **Fixed 5-State Receipt Enum**:
    - `OK`: Task completed and verification passed.
    - `NEED_DECISION`: Unresolved boundary or ambiguity encountered mid-flight; Reverse Check-in raised.
    - `HANDOFF`: Internal `subagent-relay` threshold reached; relay artifact persisted to `~/.cache/autopilot/<run-slug>/` for a fresh successor slot (internal subagent relay only—never confuse with user-initiated `.agents/skills/handoff/SKILL.md`).
    - `SPEC_INVALIDATED`: Primary code evidence refutes core Spec premises or breaks parallel contracts; plan-level hard rollback required.
    - `BLOCKED`: External hard blocker or safety redline hit.
  - **Fixed Receipt Fields**: Status code (`OK | NEED_DECISION | HANDOFF | SPEC_INVALIDATED | BLOCKED`), Commit/PR/Issue pointers written as **plain-text identifiers** (e.g., `owner/repo#2132`, never Markdown link syntax `[#2132](...)` which platform link rewriters can corrupt into `[invalid URL]`), one-line verification summary, blocker or decision point (omit if none), and detailed artifact/handoff path or plain URL. Whenever writing Markdown containing backticks to GitHub (PR/Issue bodies or comments), always use single-quoted heredocs (`cat <<'EOF'`) so backticks are never expanded by the shell. For `user-attachments` media URLs during visual closure, Commander MUST read raw bare URLs directly from the on-disk `visual-evidence.md` file or raw `visual-attach` CLI stdout (never copying URLs from subagent natural-language receipts).

## 2. Subagent Role Matrix & Reverse Check-in Protocol

Every subagent **slot at initial spawn and upon replacement** must start in a **fresh context window** with **pointer-only prompts** (target `SKILL.md` path(s) + file/Issue/PR/SHA pointers—never paste whole files, long logs, or paraphrased skill instructions; same-role cross-wave reuse is strictly bounded by Section 3's aging ceilings, no-reuse role list, and forced handoff triggers). Every subagent MUST read its target `SKILL.md` in full on step 1:

- **Planning / Decision Skills (`wayfinder:map`, `to-spec`, `to-tickets`)**: Redirect human confirmation gates into a **Reverse Check-in** to Commander. When `Planner` combines `to-spec` + `to-tickets`, it sends **one single-batch Reverse Check-in** (testing seams + 7-section Spec skeleton including `### Hard Constraints & Invariants` and `### Rejected Alternatives` under `## Implementation Decisions` whenever Grill or Prototype produced them + proposed ticket breakdown with titles, labels, blocking edges, and same-boundary bundling) and publishes only after Commander approves.
- **Execution Skills (`implement-spec`, `tdd`, `code-review`, `qa-accept`, etc.)**: Read the target `SKILL.md` in full on step 1 and run autonomously; send a Reverse Check-in to Commander **only** when hitting an unresolved boundary or ambiguity.

| Role | Scope & Responsibility | Isolation |
| :--- | :--- | :--- |
| **Scout / Researcher** | Read repo rules, code paths, or primary external docs; output concise cited Markdown note | Read-only / `~/.cache/autopilot/<run-slug>/` |
| **Griller** | Self-read `grilling` / `grill-with-docs` as a strict Staff Engineer; batch 3–5 sharpest unresolved decision questions per round (never one-by-one) to Commander via `send_message` (max 2–3 rounds to `GRILL_CONVERGED`) and emit the Grill Decision Record | Read-only fresh context (never shared with `Planner`) |
| **Evaluator** | **Conditional** (spawn only when unresolved follow-up suggestions or ADR conflicts exist): evaluate suggestions and conflicting ADRs as Adopt-Now, Reject, or Truly-Massive-Human-Facing | Read-only fresh context |
| **QA Shard Inspector** | Self-read `qa-accept` and execute 1 serial QA batch (out of 3–5 total) in an isolated worktree / verification environment; report structured defect evidence back to Commander for single `--draft` `spec` accumulation | Isolated QA worktree / DAG |
| **Prototyper / Benchmarker** | Build throwaway spike or benchmark to settle multi-option tradeoffs; report quantitative data | Temp dir or `prototype/<slug>` branch |
| **Planner** | Self-read `wayfinder` / `to-spec` / `to-tickets`; send **one single-batch Reverse Check-in** to Commander (seams + 7-section Spec skeleton with negative decision subsections when produced by Grill/Prototype + ticket table); upon approval publish via one aggregate script (`gh-issue-ops.mjs create-issue` preflight, native links, `verify-spec`) and update `GLOSSARY.md` / ADRs | Fresh context strictly isolated from `Griller` + GitHub Issue ops |
| **Implementer** | Self-read target skills (`implement-spec`, `tdd`, `git-workflow`, `pr`) and execute **1 vertical ticket** (or 1 same-boundary bundled ticket / Tier-A change) with strict file boundaries; MUST `git fetch && git rebase` onto latest target tip before `git push`. CI failure log retrieval and root-cause diagnosis are handled directly by the active subagent, returning only a concise root-cause summary to Commander; for tricky or non-deterministic failures self-read `diagnosing-bugs/SKILL.md` by pointer, and if log inspection saturates context, persist a `handoff` under trigger 3 and swap to a fresh successor before rewriting | Dedicated git worktree + branch |
| **Merger** | **On-demand** (conflict-free/fast-forward merges run via Commander's aggregate script): resolve multi-branch merge conflicts, coordinate merge order, update Draft PR (retires after wave) | Integration branch worktree |
| **Reviewer** | Self-read `code-review`; run independent review + Architecture Health Gate on full integration diff; externalize full review to `~/.cache/autopilot/<run-slug>/` or comment and return <= 15-line receipt | Read-only fresh context on integration branch |
| **Fixer** | Address all Reviewer findings cleanly in one focused pass; MUST `git fetch && git rebase` before pushing. CI failure log retrieval and root-cause diagnosis are handled directly by the active subagent, returning only a concise root-cause summary to Commander; for tricky or non-deterministic failures self-read `diagnosing-bugs/SKILL.md` by pointer, and if log inspection saturates context, persist a `handoff` under trigger 3 and swap to a fresh successor before rewriting | Integration branch worktree |
| **Downstream Propagator** | Sync/adapt/verify/merge **1 downstream repository** (format fixes MUST run `devbox --run-id <ID> fmt-diff --workdir <repo>`, auto-fetching and applying locally without hand-parsing stdout with regex) | Strictly 1 repo = 1 fresh context (never reused across repos) |

## 3. Step-Budget Compression, Worker Pool, Slot Isolation & Forced Handoff Triggers

Never let a single subagent drag on until its context bloats, never exhaust subagent session quotas prematurely, never contaminate cross-skill reasoning by reusing slots across roles, and never burn Commander turn steps on serial housekeeping. Enforce **4 step-budget compression rules**, **cross-skill slot isolation**, **bi-state checkpointing**, and **mid-flight forced handoff**:

- **Batching-First (Aggregate Scripts & Same-Turn Concurrency)**:
  - `Planner`'s approved Spec + N ticket creation/linking/status/`verify-spec` pass and Commander's wave-level PR merge + `MERGED` verification + issue closure MUST be executed via **one single aggregate script** (with `set -e`), never serial per-item `gh` calls. All `gh-issue-ops.mjs` status transitions (`In progress` / `In review` / `Done`) are owned exclusively by Commander batch scripts so `Implementer` focuses strictly on code and tests.
  - Dispatching a wave of subagents and calling `conversations:read` to collect a finished wave's outputs MUST happen concurrently in the same turn.
- **Fixed 4–5 Slot Worker Pool & Cross-Skill Slot Isolation**:
  - **Cross-Skill Slot Isolation (Hard Rule)**: Cross-skill roles—especially **`Griller` and `Planner`**—MUST **NEVER** share or reuse the same context slot. Always spawn `Planner` in a fresh context so adversarial debate history cannot bias spec/ticket structure.
  - **Fresh-by-Default Short-Lived Subagents & Role Decoupling (Prevent Context Snowball)**: Never bundle coding + multi-round remote build/test + conflict rebase + PR merge into one 100+ step mega-subagent. Decouple **Coding (`Implementer`)**, **Remote Verification (`Verifier`)**, and **PR Rebase/Merge (`Merger`)**, and default to **1 fresh context per ticket / verification pass / fix pass**:
    - **Default `send_message` Slot Reuse**: Reuse an existing same-role slot via `send_message` by default for: (a) same-PR multi-round `Fixer` passes, (b) same-PR multi-round `Verifier` passes (`<= 3` `sync-exec` rounds), and (c) linear dependent slices in the same repository (`[1/2] -> [2/2]`).
    - `Implementer`: **1 ticket = 1 fresh context** (retire immediately after completing its code slice/PR; reuse via `send_message` by default for linear dependent slices `[1/2] -> [2/2]` in the same repo or lightweight `rebase`/re-test on its *own current PR*).
    - `Verifier` (Remote Runner): **same-PR multi-round reuse via `send_message`, capped at `<= 3` `sync-exec` round-trips per fresh context**; if not converged after 3 round-trips, persist concise failure summary to `~/.cache/autopilot/<run-slug>/` and retire for a fresh successor.
    - `Fixer`: **same-PR multi-round reuse via `send_message`** across review/CI fix rounds and lightweight `rebase`/re-test on its *own current PR* (retire once the PR merges or hits a forced handoff trigger).
    - `QA Shard Inspector`: **<= 2 lightweight QA shard batches** (retire after 1 batch if it hit deep troubleshooting or large logs).
    - Maintain at most **4–5 concurrent active slots** per wave (`Worker-1..4`) so token cost stays bounded and parallel waves stay fast.
    - **Single-Turn Subagent Count Soft Warning (8–9 Subagents) & Downstream Wave-Boundary Rule**: Track total subagents spawned in the current turn; once the turn reaches **8–9 subagents**—or right after an upstream merge when **>= 7 subagents** have already been dispatched in the current turn and **>= 2 downstream repositories** remain—immediately stop opening new waves, cleanly close the active wave, externalize the checkpoint, and emit `【auto-resume: <step_fingerprint>】` so the downstream wave runs cleanly in a fresh turn before hitting the 10-subagent hard limit. To stay well inside the `<= 10` subagent budget, merge cross-repo read-only reconnaissance into **1 dual-repo `Scout`**, and allow the original `Implementer` or `Downstream Propagator` to handle their own PR's review fixes via `send_message` (reserving fresh slots for `Griller`, `Planner`, and `Reviewer`).
    - **Strictly Non-Reusable Roles (Always Fresh Context)**: `Scout`/`Researcher`, `Griller`, `Evaluator`, `Prototyper`, `Planner`, `Reviewer`, `Merger` (retires after its single wave merge), and **`Downstream Propagator` (strictly 1 repo = 1 fresh context to eliminate public/private cross-repo context bleed and privacy leaks)**.
  - Keep QA sharding within **3–5 serial batches** and bundle same-crate / same-`giant_file_locks` / same-config-family micro-fixes into 1 ticket per `to-tickets`.
- **Mandatory Pre-Push Rebase & Main-Drift Conflict Relay**:
  - Every Implementer/Fixer subagent MUST run `git fetch && git rebase` onto the target branch's latest tip before `git push` / opening a PR, minimizing merge-drift conflicts up front.
  - If `main` still drifts during sequential PR merges and causes a conflict on a queued PR, Commander MUST send a follow-up message via `send_message` to the **owning Implementer/Fixer slot** to rebase onto latest `main`, re-verify green, and force-push. Commander must **never** check out code or manually resolve code conflicts in the main context.
- **Pre-sizing rule**: 1 subagent assignment = 1 atomic phase, OR 1 QA batch, OR 1 vertical (or same-boundary bundled) ticket, OR 1 downstream repo. Never bundle exploration + implementation + review + downstream propagation into one continuous prompt.
- **Mid-flight Forced Handoff triggers** (stop immediately, write handoff note, retire slot, spawn a fresh successor):
  1. **Retry Cap**: Fixing the same test/CI/build failure reaches **2 consecutive attempts** without converging.
  2. **Scope Expansion**: Mid-task discovery reveals an extra prefactor or larger refactor than originally budgeted.
  3. **Phase Shift / Log Saturation**: A subagent has accumulated heavy source/log inspection and is about to pivot into a different phase (e.g., deep diagnosis → large code rewrite).
- **Tool Economy & Pre-Edit Verification (Fast, Low-Token Execution)**:
  - **Pre-Edit Signature Lookup & Zero-Compile Local Preflight**: Before writing new tests or cross-crate edits, run one targeted `grep` for exact enum/struct/method signatures; before handing off to a remote hot runner, run all zero-compile local checks (e.g., `dep-guard.py`, line-count ratchets, static gate scripts) locally in <1s.
  - **Compound Remote Commands, Log Redirection & One-Shot `rustfmt`**: Combine remote verification (clippy + targeted nextest + smoke) into one compound `sync-exec` command; redirect verbose build logs to remote `/tmp/*.log` and return only failure summaries (e.g., `--tail 80` and `cargo clippy --message-format=short`). Never hand-edit formatting across multiple remote round-trips—**Verifier `rustfmt` Failure Rule**: format fixes MUST run `devbox --run-id <ID> fmt-diff --workdir <repo>` (auto-fetches and applies locally; never hand-parse stdout with regex or retry whitespace edits by hand).
  - **Local-Only Source Edits & GitHub REST API Economy**: Never use `devbox exec` to run `python3 -c` / `sed` in-place code patches on a warm worker (causes escaping failures, local/remote drift, and extra `github-relay` REST API round-trips). Batch all persistent code edits in the local sandbox and verify in one compound `devbox sync-exec` round-trip.
  - **Zero LLM Polling**: Never launch a background remote compile and poll with LLM `sleep` + log-check turns; always wait synchronously inside the client (`devbox sync-exec`) so waiting burns zero LLM turns/tokens.
  - **Batch-Code, Single-Verify (No Per-Implementer Testing in Concurrent Waves)**: During concurrent multi-subagent implementation, `Implementer` subagents **MUST NOT** acquire devbox workers or run remote builds/tests individually (write code + tests and run zero-compile local checks like `rg` symbol lookups and static scripts only). Once all slices merge onto the integration branch, Commander dispatches a dedicated `Verifier` to run unified compilation and testing, looping `Verifier -> Fixer -> Verifier` via `send_message` until 100% green. (Single-ticket Tier A changes still run only targeted incremental checks before one final workspace verify.)
  - **Sub-Crate Unit Tests First**: During incremental implementation, place unit tests in L1/L2 sub-crates whenever feasible (`cargo nextest run -p <sub-crate>`) to keep compile/link loops fast and avoid mega root-crate link timeouts.
  - **Submodule Bump Full-Lib Regression**: Whenever a PR advances a git submodule pointer, `FinalVerify` MUST run the host's full `--lib` regression suite (e.g., `cargo nextest run --lib`) to catch cross-boundary breakage.
  - **Review Before FinalVerify (Never Race Ahead)**: Always finish the fast read-only `Reviewer` pass and `Fixer` cleanup **before** launching `FinalVerify`, so review-driven edits never invalidate a heavy compile.
  - **Commander-Held Persistent Hot-Runner Lease (No Per-Test Release)**: Before starting unified verification on an integration PR, Commander acquires **one** warm worker (`devbox acquire --owner <commander-owner> ...`), records its `run_id` in the state board, and passes `run_id` + `owner` to `Verifier`. **`Verifier` MUST NOT call `devbox release` after a single test pass**—the lease stays held continuously across the entire `Verify ↔ Fix` loop so `target/` stays hot and cannot be stolen mid-cycle. Commander calls `devbox release` only upon final green closure, wave-boundary `【auto-resume】` handover, or user `handoff` (and across turns, uses `devbox acquire --prefer-run-id <ID>` to reclaim the same warm worker).
  - **Post-`gh pr ready` Check-Run Creation Race Guard**: After running `gh pr ready` on repositories with GitHub Actions enabled, probe `gh run list --branch <branch>` (or allow a 15s initial probe window) before concluding `no checks reported` so newly queued check-runs are never misread as absent (skip immediately on private repositories with GitHub Actions disabled).
  - **Submodule-Safe Worktree Cleanup**: Always clean up temporary worktrees with `git worktree remove --force <path> || (rm -rf <path> && git worktree prune)` so worktrees containing initialized submodules never fail removal.
  - **Fast-Track Post-Rebase Verification**: After a pure `main`-drift rebase with no new feature changes, run only `cargo check --lib --bins` + the Spec's dedicated regression test, push, and `gh pr merge` immediately to avoid a second drift collision.
  - **Strict Separation of Static Gates and Heavy `--test integration`**: During final verification, run lightweight/zero-compile static gates (`fmt` / `gate-check` / Python gates) separately from heavy `--test integration`; default to `--lib` + targeted unit tests and only compile `--test integration` when changes touch integration-test coverage, preventing a 600s compound-command timeout from silently skipping static gates.
  - **Millisecond Pre-Check with `git merge-tree` on High-Concurrency Main**: Before launching final verification or merging, run `git fetch origin <base> && git merge-tree --write-tree origin/<base> HEAD` and check its output for `CONFLICT` (do **not** treat any non-zero exit code alone as a merge conflict) to detect drift conflicts in milliseconds; if `CONFLICT` is present, rebase first, run one fast-track re-verification, and merge immediately.
  - **Pointer-Only Dispatch**: Pass Issue numbers, file paths, and line ranges—never inline full Spec text or large source files in subagent prompts.
- **Plan-Level Hard Rollback (`SPEC_INVALIDATED`) & Wave Suspension**:
  1. When primary code evidence falsifies core Spec premises, external APIs/type invariants, or parallel ticket file/interface boundaries (see `references/decision-and-evidence.md` Section 4), `Implementer` MUST stop immediately (never hack around or silently bypass the Spec), persist primary evidence and falsified premises to `~/.cache/autopilot/<run-slug>/`, and return a `<= 15`-line `SPEC_INVALIDATED` receipt.
  2. Commander verifies the evidence and **suspends new wave dispatches**: independent in-flight slots unaffected by the broken contract may finish cleanly, while in-flight slots contaminated by the invalidated contract stop merging immediately.
  3. Commander rolls back to Phase 1: depending on severity, dispatch a fresh `Griller` (to re-arbitrate direction) + a fresh `Planner` to revise the Spec **in place** (updating `## Implementation Decisions` and `### Rejected Alternatives`) and affected tickets.
  4. **Ticket & `verify-spec` Consistency Discipline (Zero Script Changes)**: Prefer revising affected incomplete sub-tickets **in place** (title/body/blocking edges) to keep denominator `N` unchanged; if adding new sub-tickets is unavoidable, `Planner` batch-renumbers `[i/N]` across all linked sub-tickets in one aggregate script (satisfying `N == subIssues.length`), marks obsolete sub-tickets `Done` noting "superseded by revision" while keeping `--assignee @me`, and re-runs `gh-issue-ops.mjs verify-spec` to green.
  5. **Integration Branch Cleanup**: Before resuming Phase 2, explicitly `revert` commits on the integration branch contaminated by the invalidated premise (or rebuild a clean integration branch), and rebuild or rebase affected worktrees onto the revised contract.

## 4. External Checkpoint Schema (Wave-Boundary Resume)

Trigger thresholds, clean-boundary gating (`0` active background subagents), bare bi-state sentinel rules (`【auto-resume: <step_fingerprint>】` / `【auto-finished】`), and watchdog behavior are defined in `go/SKILL.md`. Persist the checkpoint to a primary Spec Issue comment or `~/.cache/autopilot/<run-slug>/checkpoint.md` with these exact fields:
- Primary Spec `#N`, merged PRs, and closed tickets so far
- Remaining pending tickets for the next wave (with blocking edges)
- `spec_invalidated_count: <0|1|2>` (persisted across `【auto-resume: ...】` turns to enforce the 2-rollback anti-thrashing guardrail)
- Active/reusable slot IDs only if a PR still needs lightweight rebase/re-test or a `QA Shard Inspector` has remaining quota (e.g., `Worker-1 (QA Shard, 1/2)`; never list retired single-ticket slots or non-reusable roles)
- Exact first action to take upon resume

## 5. Standardized Internal Subagent-Relay Artifact (`subagent-relay`, Zero Repo Pollution)

> **Strict Boundary**: This section applies **only** to internal Commander ↔ subagent bounded-context relay (`subagent-relay`). Whenever the **user** initiates a cross-session handoff ("handoff", "hand off", "pass to the next agent"), do **not** use local `~/.cache/autopilot/` files—immediately switch to `.agents/skills/handoff/SKILL.md` (PR-first handoff + PR/Issue comment + 3–5 line baton-pass prompt) and do **not** emit `【auto-resume: ...】`.

Write internal `subagent-relay` notes, review reports, and research notes that need cross-subagent consumption to a shared persistent directory outside the tracked repository workspace (e.g., `~/workspace/.agent-tmp/<spec>/` or `~/.cache/autopilot/<run-slug>/`; `%LOCALAPPDATA%\autopilot\<run-slug>\` on Windows — zero repo pollution) or post them directly as a Draft PR / Issue comment and pass the URL, ensuring every successor across isolated containers/sandboxes can read them reliably (avoiding container-local `/tmp/*.md` broken links); strip all secrets/tokens.

```markdown
# Subagent Relay: <task / ticket / repo name>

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