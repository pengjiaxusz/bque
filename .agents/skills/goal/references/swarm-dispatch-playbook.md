<!-- PENGJ_TEMPLATE_START -->
# L0 Swarm Dispatch, Concurrency & Handoff Playbook

Operational playbook for **L0 `Goal Director`** running atop `agent-bus` (`scripts/bus`).

## 1. Capacity Check & Smart Weighting

Before every wave, run read-only capacity inspection (never probe via `dispatch`):
```bash
bus accounts --refresh --json
```
- **Respect Effective Concurrency**: `K = min(available_slots, file_disjoint_frontier_tracks)`. Never dispatch extra tracks that touch overlapping modules or shared lockfiles.
- **Weight Tagging (Gradual Shedding)**:
  - `Discovery Scout` / `Independent Judge` / `Skill Evolver`: `--weight small`
  - Single-module `/go` track or lightweight `Racer` spike: `--weight medium`
  - Multi-crate `/go` refactor or `Consolidator`: `--weight large --timeout 5400 --stall 900 --active-stall 1800`
- **Quota Efficiency**: Let `agent-bus` prioritize accounts with `WASTE` (expiring weekly quota) and healthy `HEAD` headroom automatically; never pin an account unless isolating a special environment.

## 2. Prompt Packaging for L1 Workers

Every `--prompt-file` written by L0 must stay concise and self-contained (zero source-code dumps):
1. **Skill Prefix**: First line explicitly mounts the exact skill (`@gh /go`, `@gh /go /qa-accept`, `@gh` + `skill-evolver`, etc.).
2. **Goal Pointer**: Link to the pinned GitHub Goal Issue + Milestone + target repo/branch.
3. **Hard Scope Fence**: Explicit list of owned directories/modules and forbidden paths so parallel tracks stay file-disjoint.
4. **Local Subagent Encouragement**: Explicitly remind every L1 `Remote Worker` to use its own parallel `Local Subagent` pool (L2) to keep its main context lean.
5. **Compact Receipt Contract**: Require a `<= 15`-line final summary (PR URL, merge status, measured delta, and any `S0/S1` or repeated-failure evolution signal).

## 3. Merge Strategy (Throughput Without Rebase Churn)

- **Disjoint Tracks (Default)**: Each `/go` `Track Commander` owns a non-overlapping module/crate boundary and self-merges directly to `main` (per `/go` Stage 3).
- **Coupled Cross-Track Changes**: When `>= 2` parallel tracks must modify shared interfaces or config files, instruct each track to stop at a green PR (no direct merge). Once all coupled PRs are green, L0 dispatches **1 dedicated `Consolidator` worker** (`--weight large`) to merge them in order, run full-workspace default + all-features regression, and report back.

## 4. Watchdog Hygiene & Zero Polling Waste

- Trust Watchdog's 15s zero-token monitoring; **never** loop `bus read` while workers are running.
- On `stalled` callback, check `activity=`: if `active_generating` or `subagent_running`, run `bus watch extend <tabId> --add 1800` instead of interrupting.
- On `completed` callback: run `bus read <tabId> --last` -> verify PR/evidence landed -> immediately run `bus close <tabId>` to free the slot and prevent orphan tabs (resets in place to a blank idle tab by default: held under the parent for reuse by the next `bus dispatch --parent` when parent-owned, or moved to the global idle pool on quota limits, TTL expiry, or explicit `--release-global`; **never pass `--force-close` on routine cleanup to bypass the Warm Idle Pool**—use `--force-close` only for broken, stuck, or corrupted tabs).
- At round boundaries, run `bus watch prune`.

## 5. L0 Proactive Hot Handoff & Overnight `bus poll`

- **Active Handoff**: When L0 hits `>= 2` context compactions or `25-30` turns, write a 4-section briefing (Red Lines, Goal Issue URL, Round Snapshot, In-Flight Watches) and execute:
  ```bash
  bus parent handoff <oldTabId> --prompt-file /tmp/goal-handoff.md --weight medium --label "goal-director-rN" --json
  ```
- **Overnight / Multi-Day Zero-Token Mode**: Instead of keeping an idle L0 tab waiting across long windows, register a declarative `bus poll` rule (`github_query` on the Goal Milestone or `command` running `gh-issue-ops.mjs frontier --json`) with `maxConcurrent: 1` and `dispatch_new` to wake a fresh L0 `Goal Director` only when new frontier work or round completion is detected.
<!-- PENGJ_TEMPLATE_END -->