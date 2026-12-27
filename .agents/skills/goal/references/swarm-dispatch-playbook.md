<!-- PENGJ_TEMPLATE_START -->
# L0 Dual-Track Swarm Dispatch, Adversarial Wayfinding & Handoff Playbook

Operational playbook for **L0 `Goal Director`** running atop `agent-bus` (`scripts/bus`).

## 1. Capacity Check & Dual-Track Slot Allocation

Always inspect capacity via read-only query before dispatching (never probe with `dispatch`):
```bash
bus accounts --refresh --json
```
- **Dual-Track Slot Allocation**:
  - First allocate up to `K_exec = min(available_slots, file_disjoint_ready_frontier_tracks)` to **Track B (`Track Commander` `@gh /go`)** so finalized specs land immediately with zero file collisions.
  - Allocate remaining spare slots (`1-2` concurrent) to **Track A (`Horizon Explorer` or `Wayfinder Lead`)** so next-epoch sub-directions are refined in parallel without stalling execution.
- **Weight Tagging (pairs with progressive quota handoff)**:
  - `Horizon Explorer` / `Independent Judge` / `North Star Auditor` / `Skill Evolver`: `--weight small`
  - `Goal Bootstrapper` / `Wayfinder Lead` / single-module `/go` track / lightweight `Racer`: `--weight medium`
  - Multi-crate heavy `/go` track or `Consolidator`: `--weight large --timeout 5400 --stall 900 --active-stall 1800`
- **Quota Efficiency**: Let the gateway auto-select accounts prioritizing expiring `WASTE` weekly quota and `HEAD` headroom; avoid pinning accounts unless required.

## 2. L1 Role Dispatch Templates (Keep `/tmp/prompt-*.md` Minimal)

Never stuff business source code into L0 prompts. Every `/tmp/prompt-*.md` must include:
1. **Skill Prefix**: Explicit target role & skills (`@gh`, `@gh /go`, `@gh` + `wayfinder` + `grill-with-docs`, `@gh` + `skill-evolver`).
2. **Single Source of Truth Pointer**: Pinned Goal Issue URL, relevant sub-goal Milestone / `wayfinder:map`, and target repo / default branch.
3. **Role-Specific Contract**:
   - **`Goal Bootstrapper` (Phase 0)**: Act as Proxy-Human; spawn L2 `Scout` + `Griller` (`grill-with-docs`) in strict context isolation to distill the user's raw notes into the pinned Goal Issue (North Star, Taste & Invariants, Epoch 1 Seed Fog). Do not write a full static roadmap.
   - **`Horizon Explorer` (Step 1)**: Inspect latest `main` (via L2 `Scout`) + Goal Issue `Living Fog of War` + previous epoch emergent signals; optionally run 1-2 adversarial Proxy-Human vs. Strategist turns; propose `1-3` highest-leverage sub-directions for the current stage, invalidate stale fog, prune off-mission ideas to `Out of Scope`, and update the Goal Issue.
   - **`Wayfinder Lead` (Step 2)**: Hold the Goal Issue constitution as **Proxy-Human**; spawn L2 subagents to run **`wayfinder` + `grill-with-docs` + `research` + `prototype`** (never self-Q&A in one context). Converge the assigned sub-direction into committed ADRs, Glossary updates, finalized Spec, and conflict-free frontier tickets; feed any unripe deeper questions back into `Living Fog of War` instead of force-splitting them.
   - **`Track Commander` (Step 3)**: Mount `@gh /go` with finalized Spec/ADR/ticket pointers (enter `/go` finalized-spec fast-track; skip redundant grilling) and a hard file-scope fence ensuring zero overlap with sibling tracks. Report any newly discovered structural gaps or emergent modules in the final receipt.
4. **Concise Receipt Contract**: Require a `<= 15`-line final reply containing: PR/Issue links, landed state, measured deltas, **emergent signals for `Living Fog of War`**, and whether an evolution signal triggered.

## 3. Merge Strategy (High Throughput, Zero Collisions)

- **File-Disjoint Tracks (Default)**: Each `/go` `Track Commander` runs self-verification and remote CI, then **self-merges linearly to `main`**.
- **Cross-Track Coupled Tracks**: If `>= 2` parallel tracks inevitably touch shared interfaces or global manifests, stop each at a green PR; once all are green, L0 dispatches **1 dedicated `Consolidator`** (`--weight large`) to merge sequentially and run full-workspace regression.

## 4. Watchdog Hygiene & Warm Idle Pool Recycling

- Trust the Watchdog's 15s zero-token polling; **never** poll `bus read` in a tight loop while workers run.
- On `stalled` callback, check `activity=`: if `active_generating` or `subagent_running`, extend with `bus watch extend <tabId> --add 1800` instead of killing live work.
- On `completed` callback: verify outputs with `bus read <tabId> --last` -> immediately run `bus close <tabId>` to free the slot and prevent orphan tabs (by default it resets in place to a blank idle tab: parent-owned tabs stay reserved for the parent's next `bus dispatch --parent` and automatically fall back to the global idle pool on quota limits, TTL expiry, or explicit `--release-global`; **never add `--force-close` on routine cleanup to bypass the Warm Idle Pool**—use `--force-close` only when a tab is broken, stuck, or corrupted); run `bus watch prune` at the end of each epoch.

## 5. L0 Proactive Handoff & Overnight `bus poll`

- **Proactive Handoff**: After `>= 2` compactions or `25-30` turns, write a 4-section handoff brief (L0 red lines, Goal Issue URL, current epoch & dual-track snapshot, active watch list) and hand off atomically:
  ```bash
  bus parent handoff <oldTabId> --prompt-file /tmp/goal-handoff.md --weight medium --label "goal-director-eN" --json
  ```
- **Overnight / Multi-Day Zero-Token Waiting**: Configure declarative `bus poll` (`github_query` watching the Goal Milestone/Issue or `command` running `gh-issue-ops.mjs frontier --json`, with `maxConcurrent: 1` and `dispatch_new`) to wake a fresh L0 only when frontiers unfreeze or an epoch completes.
<!-- PENGJ_TEMPLATE_END -->