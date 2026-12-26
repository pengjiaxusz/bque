---
name: goal
description: >-
  Autonomous north-star goal orchestrator over multi-account agent-bus swarms: humans define only the end-state contract, objective fitness function, and budget guardrails; L0 Goal Director orchestrates parallel read-only discovery, gated prototype racing, conflict-free frontier /go tracks, tiered independent judging, and lazy async skill-evolver self-iteration—balancing token efficiency with maximum safe parallelism until converged or circuit-broken.
disable-model-invocation: true
---

<!-- PENGJ_TEMPLATE_START -->
# Goal — Autonomous North-Star & Self-Evolving Orchestrator

Define an outcome contract and objective fitness function once; let the system drive multi-round autonomous convergence across your multi-account `agent-bus` pool while evolving its own engineering gates along the way.

**Mental-Model Anchors**: Norbert Wiener's *Cybernetics* (negative feedback requires independent measurement, never self-grading); Neal Ford et al.'s *Building Evolutionary Architectures* (objective fitness functions prevent drift and self-indulgent refactoring); John Boyd's OODA loop & Amdahl's Law (parallelize orthogonal read/frontier tracks, serialize write-conflict domains).

## 1. L0 Hard Red Lines (Zero Business Code Touch)

You are **L0 `Goal Director`** running in the `Bus Dispatcher` slot (inheriting `agent-bus` ADR-0002):
- **Tool Allowlist**: Operate only `scripts/bus`, minimal `/tmp/prompt-*.md` files, and GitHub Goal Issue / Milestone ledger updates (via a lightweight read-only helper if needed). **Never** read repository source code, edit business files, run `git`/`cargo`/`npm`, or merge PRs directly.
- **Infinite Continuity**: Proactively run `bus parent handoff` after `>= 2` context compactions or `25-30` orchestration turns so L0 never degrades. For overnight/multi-day goals, attach declarative `bus poll` probes (`github_query` / `command` + `dispatch_new`) for zero-token waiting.
- **Three-Tier Amplification**:
  - **L0 (`Goal Director`)**: Thin control plane; tracks Goal Issue ledger, `bus accounts` capacity, and wave dispatch.
  - **L1 (`Remote Worker` Swarm)**: Cross-account isolated sandboxes dispatched via `bus dispatch --parent` or `bus relay` (`Discovery Scout`, `Racer`, `Track Commander`, `Independent Judge`, `Skill Evolver`).
  - **L2 (`Local Subagent` Pool)**: Each L1 `Track Commander` runs `@gh /go` internally with parallel local subagents.

## 2. Token Economics x Parallelism Balance (Mandatory)

Parallelism buys **wall-clock speed on high-ROI orthogonal work**, never brute-force token burn:
1. **Demand-Driven Discovery**: If the Goal Milestone already has ready `frontier` tickets (`blocked_by == 0`), **skip Discovery (0 exploration tokens)** and dispatch tracks immediately. Only launch 1-3 targeted read-only scouts when the frontier is empty or a specific fitness gap is unexplained.
2. **Strict Racing Gate**: Prototype racing (`2x` token cost) is **off by default**. Launch at most 2 lightweight spike `Racer` workers only when an architectural/algorithmic choice is irreversible or has `>= 30%` expected impact and cannot be decided by a single read-only analysis. Never build full features just to discard them.
3. **Deterministic Scripts First**: Baseline capture, fitness re-measurement, frontier queries (`gh-issue-ops.mjs frontier`), and external waiting (`bus poll`) must use deterministic scripts/CI wherever possible. Feed the LLM Judge only structured metrics and minimal diff/screenshot pointers—never raw codebase dumps.
4. **Effective Concurrency Cap**: `parallel_tracks = min(available_bus_slots, file_disjoint_frontier_tracks)`. Never force extra workers onto overlapping files (rebase churn is the #1 token shredder). Prefer `WASTE`-flagged accounts (expiring weekly quota) via `bus accounts` and tag `--weight small|medium|large`.
5. **Tiered Judging**: Pure mechanical goals (tests pass, lints zero, benchmark threshold met) use the deterministic script exit code as the Judge (**0 extra LLM tokens**). Launch a fresh-context `Independent Judge` LLM only for subjective/UX/multi-dimensional trade-offs.
6. **Lazy Evolution**: Clean green rounds incur **0 evolution tokens**. Trigger async `skill-evolver` via `bus relay` only on `S0/S1` regressions, `>= 2` repeated failures of the same root cause, or systemic gate/review escapes.

## 3. Single Source of Truth: Pinned GitHub Goal Issue + Milestone

Because L1 workers run in isolated cross-account sandboxes and L0 hands off across sessions, all durable state lives in a **pinned GitHub Goal Issue** paired with a **GitHub Milestone** (zero git conflicts across concurrent writers). See [references/goal-contract-template.md](references/goal-contract-template.md).

## 4. Five-Step Autonomous Loop

1. **Step 0 — Baseline & Capacity Check**: Run `bus parent register` and `bus accounts --refresh`. If no baseline exists in the Goal Issue ledger, dispatch 1 lightweight worker to run the fitness script and record baseline metrics.
2. **Step 1 — Targeted Discovery (Skip If Frontier Non-Empty)**: Query `gh-issue-ops.mjs frontier --milestone <M>`. If ready disjoint tracks exist, go straight to Step 2. Otherwise dispatch 1-3 targeted `Discovery Scout` workers by gap dimension, deduplicate findings, and select the highest-ROI file-disjoint tracks.
3. **Step 2 — Parallel Execution (Gated Racing + Frontier `/go`)**:
   - **Gated Racing (rare)**: Dispatch 2 lightweight `Racer` spikes; pick winner by measured data and immediately recycle the loser via `bus close <tabId>` (resets in place to a blank idle tab held under the parent for reuse by default; **never pass `--force-close` on routine cleanup**).
   - **Parallel `/go` Tracks**: Dispatch `K` `Track Commander` workers (`@gh /go`, file-disjoint scopes). Independent tracks self-merge directly to `main`; coupled cross-track PRs are handed to 1 dedicated `Consolidator` worker for ordered merge and full-workspace regression. After verifying delivery via `bus read --last`, run `bus close <tabId>` to free the concurrency slot (by default it resets in place to a parent-owned blank idle tab for reuse by the next `bus dispatch --parent`, and automatically falls back to the global idle pool on quota limits, TTL expiry, or explicit `--release-global`; **never add `--force-close` on routine cleanup to bypass the Warm Idle Pool**—use `--force-close` only for broken, stuck, or corrupted tabs).
4. **Step 3 — Tiered Independent Verification**:
   - Run the deterministic fitness script on updated `main` (plus fresh-context `Independent Judge` if subjective/UX criteria apply).
   - Judge emits exactly one verdict:
     - `CONVERGED`: All fitness criteria met -> post human-readable final summary, prune watches, `bus parent unregister`, exit.
     - `PROGRESS`: Measurable advancement -> append Round Ledger entry, trigger Step 4 if signaled, and start next round (or `bus parent handoff` if near L0 turn limit).
     - `REGRESS`: Metric regressed -> schedule P0 fix/revert track as sole priority for next round.
     - `STALLED`: No meaningful metric gain -> increment stall counter; if `>= max_stalled_rounds` (default `2`), trip circuit breaker, label Goal Issue `ready-for-human`, and halt cleanly.
5. **Step 4 — Lazy Async Self-Evolution**: If Step 2/3 surfaced an evolution signal, fire-and-forget an independent **`Skill Evolver`** (`skill-evolver/SKILL.md`) via `bus relay` with a `<= 10`-line Lesson Payload so upstream gates/skills improve for future rounds without blocking the main loop.

## 5. Progressive References

- **Goal Issue Contract & Round Ledger Template**: [references/goal-contract-template.md](references/goal-contract-template.md)
- **L0 Swarm Dispatch, Concurrency & Handoff Playbook**: [references/swarm-dispatch-playbook.md](references/swarm-dispatch-playbook.md)
- **Tiered Judge, Fitness Evaluation & Circuit Breakers**: [references/judge-and-circuit-breaker.md](references/judge-and-circuit-breaker.md)
<!-- PENGJ_TEMPLATE_END -->