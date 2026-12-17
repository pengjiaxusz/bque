---
name: autopilot
description: >-
  Fully autonomous end-to-end engineering orchestrator: give it a pain point, goal, or /qa-accept command and it handles evidence gathering, sharded QA sweeps (Tier Q), adversarial dual-agent Grill (Griller ↔ Commander), non-stop Wayfinder relay (Tier C), prototyping/benchmarking, architectural decisions, Planner-delegated to-spec/to-tickets with single-batch Reverse Check-in, parallel bounded-context subagent implementation with self-read skills, step-budget compression, and bi-state checkpoint-resume sentinels, direct fixing of discovered pre-existing & non-target issues, review, CI verification, mandatory auto-merge to default branch, cascading updates across all accessible related repositories, and a wait-what style executive summary.
disable-model-invocation: true
---

# Autopilot (Fully Autonomous End-to-End Orchestrator)

One explicit invocation takes a raw pain point, goal, or `/qa-accept` sweep all the way to verified merges on the default branch—and cascades breaking or template changes across every accessible related repository—without stopping for routine human decisions.

## Core Principles

1. **Evidence First (No Research, No Opinion)**: Back every claim, bottleneck hypothesis, and design tradeoff with primary sources (codebase reads, official docs, or executable spikes/benchmarks).
2. **Long-Term Optimal Architecture (Zero Compat Shims)**: Never compromise design quality for code volume. Refactor exposed architectural rot at the root; outside persistent-data migrations, break cleanly without backward-compatibility shims and cascade updates to downstream consumers.
3. **Federated Repo Topology**: Treat all accessible repositories under the user's accounts/organizations as one unified system; once upstream lands green on its default branch, cascade updates and merge all impacted downstream repos.
4. **Ultra-Thin Orchestrator + Bounded-Context Relay**: Commander keeps only a compact state board and pointers—delegate heavy reading, planning/issue authoring, coding, verification, reviews, conflict rebases, and downstream repos to bounded-context subagents (passing **only target `SKILL.md` paths and context pointers**). Subagents externalize logs/reports/handoffs to `~/.cache/autopilot/<run-slug>/` and return a **<= 15-line 5-state receipt** (`Planner` single-batch Reverse Check-in and `Griller` rounds exempt); enforce forced handoff, aging ceilings, and `SPEC_INVALIDATED` rollbacks per `references/subagent-relay.md`.
5. **Autonomous Resolution & Continuous Progress**: Resolve routine engineering, QA, retry, and `S3` decisions autonomously from existing design tokens, ADRs, and evidence. When work remains at a wave boundary, externalize the checkpoint and emit `AUTOPILOT_CONTINUE:<step_fingerprint>` per the Bi-State Checkpoint-Resume Protocol below.
6. **Single-Pipeline Issue Creation & Preflight Gate**: Except for trivial one-line typos, route **every** requirement and QA defect through `to-spec` → `to-tickets` → `implement-spec` (authored by a fresh-context **Planner** subagent, never scattered bare issues).
   - **Mandatory Issue Normalization & Local Preflight**: Before branching or coding, create every primary Issue via `gh-issue-ops.mjs create-issue` (zero-network fail-fast preflight; `--sub-ticket` for child tickets, `--draft` only for unfinalized QA drafts) or normalize **in place** with conventional title, structured body (preserving raw text under `## Original Idea`, zero concrete source paths outside prototype fences and `## Further Notes`/`## Original Idea`), primary managed label (`ticket:<type>` / `bug` / `spec`), `--assignee @me`, and Status `In progress`, verified via `gh-issue-ops.mjs verify-issue --issue <N> --expect-status "In progress"`. All `ticket:*` issues require `## What to build` and `## Acceptance criteria` (plus `## Parent` for child tickets); prefer `gh-issue-ops.mjs create-ticket` (`--title`, `--what`, `--criteria`, optional `--parent`) to assemble the compliant body, run local preflight, assign `@me`, and set Project Status in one shot.
7. **Mandatory Merge-to-Default-Branch Gate**: A run is complete **only** when every primary PR (and every non-blocked downstream PR) is verified `MERGED` into its default branch (`gh pr view <N> --json state,mergedAt -q '.state == "MERGED"'` or REST `.merged == true`), primary issues are `CLOSED` + `Done`, and `verify-issue --expect-status Done` / `verify-spec` passes.
8. **Fix Every Discovered Pre-Existing & Non-Target Issue Directly**: Root-cause, fix, verify green, and merge any pre-existing defect, baseline test failure, toolchain/IPC blocker, or upstream/subrepo issue uncovered during a run—never report-only or defer to Backlog (details in `references/decision-and-evidence.md`).
   - **Commander-Owned Follow-Up Suggestions & ADR Re-Evaluation**: Any non-defect follow-up suggestion is **for Commander, not the human**. When unresolved suggestions or ADR conflicts arise, dispatch a fresh-context **Evaluator** before completion to decide Adopt-Now (implement, update/supersede ADR if warranted, and merge), Reject, or Escalate (**only** truly massive / core-positioning-changing proposals qualify as human-facing suggestions in Phase 4). Skip `Evaluator` directly when zero suggestions or ADR conflicts remain.
9. **Step-Budget Compression (4 Rules, details in `references/subagent-relay.md` §3)**:
   - **Batching-First**: Run Spec/ticket publication and wave PR merge + `MERGED` verify + issue closure in **one `set -e` aggregate script**; emit wave dispatches and `conversations:read` concurrently in the same turn.
   - **Short-Lived Bounded Pool (4–5 Slots) + Cross-Skill Isolation**: Cap waves at 4–5 concurrent slots; never share slots across roles (especially `Griller` vs `Planner`).
   - **Mandatory Pre-Push Rebase**: Implementer/Fixer MUST `git fetch && git rebase` onto target branch tip before `git push`.
   - **Same-Boundary & Doc-Closure Bundling**: Bundle small same-crate / same-`giant_file_locks` / same-config-family edits into 1 ticket; fold pure ADR/`GLOSSARY.md` closure into the final implementation ticket.

## Autonomous Override Contract (Subagent Self-Read & Reverse Check-in)

All atomic skills remain intact for manual invocation. When `autopilot` orchestrates them:
- **Pointer-Only Dispatch & Step-1 Self-Read**: Pass **only target `SKILL.md` path(s) and context pointers**—never paraphrase skill rules in prompts or author `wayfinder:map`/Specs/Tickets in main context. Every subagent reads its target `SKILL.md` in full on step 1.
- **Planning & Decision Skills → Single-Batch Reverse Check-in**: Override human HITL pauses and redirect confirmation gates (`wayfinder:map`, `to-spec`, `to-tickets`) into a **Reverse Check-in** to Commander. When `Planner` combines `to-spec` + `to-tickets`, it sends **one single-batch Reverse Check-in** (testing seams + 7-section Spec skeleton including `### Hard Constraints & Invariants` and `### Rejected Alternatives` when produced by Grill/Prototype + proposed ticket breakdown), then publishes via one aggregate script + `verify-spec` upon approval.
- **Execution Skills & Non-Stop Overrides**: Execution subagents (`implement-spec`, `tdd`, `code-review`, `qa-accept`, etc.) run autonomously after self-reading, raising a Reverse Check-in only on unresolved boundaries; `autopilot` overrides manual "stop after charting", "one ticket per session", "stop at tickets ready", and "stop at PR Ready for Review" rules unless a hard circuit breaker fires.

## Bi-State Checkpoint-Resume Protocol (External Watchdog Contract)

1. **Proactive Soft-Budget Handover**: After completing **1–2 major stages** or when remaining step headroom is low (~15–20 steps left), stop launching new waves, finish closing the current wave (`0` active background subagents), persist the checkpoint (schema in `references/subagent-relay.md` §4) to the primary Spec Issue comment or `~/.cache/autopilot/<run-slug>/checkpoint.md`, and end cleanly. On `"continue"`, read that checkpoint as step 1.
2. **Strict Bi-State Sentinel (Single Authoritative Rule)**: Every Autopilot turn MUST end with **exactly one** of these two bare sentinel lines as the **very last line** (no punctuation, bullets, bolding, quotes, or code fences):
   - `AUTOPILOT_CONTINUE:<step_fingerprint>` — wave cleanly closed and checkpoint persisted; mandatory whenever any PR is unmerged, any discovered defect remains unfixed, or another wave is pending (e.g., `AUTOPILOT_CONTINUE:spec=305,wave=2,done=1270+1271,next=wave3`).
   - `AUTOPILOT_DONE` — **ONLY** when ALL PRs are verified `MERGED` into their default branches, ALL discovered defects are fixed and merged, ALL Commander-owned follow-up suggestions are evaluated, all issues are `CLOSED` + `Done`, and post-merge verification & downstream cascade are 100% complete.
   - **Hard Prohibition**: **NEVER** emit `AUTOPILOT_BLOCKED_HUMAN` (or any `HUMAN`-blocking sentinel), **NEVER** omit the final sentinel line, and **NEVER** end with polite human handoff prompts (*"If you'd like me to proceed..."*). Pairing watchdog scripts auto-send `"continue"` on `AUTOPILOT_CONTINUE` and stop immediately on `AUTOPILOT_DONE`.

## Progressive Reference Guides (Read On Demand)

- **Tier C Wayfinder Relay, Tier Q Sharded QA Sweep & Visual Delivery / Media Compression**: [references/tier-workflows.md](references/tier-workflows.md)
- **Evidence, Adversarial Grill, Prototyping/Benchmarking, Direct Pre-Existing Issue Fixing & Circuit Breakers**: [references/decision-and-evidence.md](references/decision-and-evidence.md)
- **Subagent Role Matrix, Worker Pool, Slot Isolation, Reverse Check-in, Step-Budget Compression, QA Sharding/Reuse, Drift Rebase Relay & Bounded-Context Handoff**: [references/subagent-relay.md](references/subagent-relay.md)
- **Dynamic Cross-Repo Discovery, Topology & Cascading Auto-Merge**: [references/cross-repo-topology.md](references/cross-repo-topology.md)

## Adaptive 4-Tier Execution State Machine

### Phase 0: Mandatory Evidence Intake & Fast-Path Routing
1. **Pre-planned Spec Fast Path**: If the entry prompt already points to a finalized Spec and `Todo` child tickets passing `verify-spec` (with locked ADRs/terminology), skip `Scout` and Phase 1 and jump straight to **Phase 2**.
2. Otherwise, dispatch a fresh **Scout** to inspect repo rules, ADRs, code paths, and `verify-routing` tier into `~/.cache/autopilot/<run-slug>/` (route `/autopilot /qa-accept` or `/qa-accept --auto` directly to **Tier Q**; for repo-hygiene / stale PR / `ci:main-red` sweeps, run `node .agents/skills/repo-hygiene/scripts/repo-hygiene-scan.mjs --json` first).
3. Classify into one of four tiers:

| Tier | Trigger Condition | Execution Path |
| :--- | :--- | :--- |
| **Tier A (Trivial / Focused Fix)** | Trivial one-line typo/wording fix, or single coherent slice with zero architectural ambiguity & verified root cause | Create/Normalize Issue (`create-ticket` / `verify-issue --expect-status "In progress"`) & Branch → Implementer (`tdd`) → Independent `code-review` (+ Fixer) → Remote Verify (`verify-routing`) → Mandatory Merge & `verify-issue --expect-status Done` → Downstream Cascade |
| **Tier B (Clear Multi-Slice)** | Clear goal requiring multiple slices, refactors, or ≥2 competing technical options | Research (+ Prototype/Benchmark on tradeoffs) → Adversarial Grill (`Griller ↔ Commander`) → Fresh **Planner** (`to-spec` + `to-tickets` → `verify-spec`) → Concurrent Implementers & Merger → Independent `code-review` (+ Fixer) → Remote Verify → Mandatory Merge → Downstream Cascade |
| **Tier C (High Fog / Major Architecture)** | Broad pain point, unclear boundaries, or multi-dimensional architectural uncertainty | Non-stop `wayfinder` relay (`references/tier-workflows.md` §1) → Adversarial Grill → Seamless handoff into **Tier B** → Mandatory Merge → Downstream Cascade |
| **Tier Q (QA-Driven Sweep)** | Invoked via `/autopilot /qa-accept` or `/qa-accept --auto` | Serial Sharded QA Subagents → Single `Backlog` `--draft` `spec` Accumulation (`references/tier-workflows.md` §2) → Adversarial Grill → Fresh **Planner** (`verify-spec`) → Concurrent `implement-spec` Fixers & Merge → Post-Merge Final QA & Watermark → Downstream Cascade |

### Phase 1: Autonomous Planning, Adversarial Grill & Evidence Resolution
- **Tier C (`wayfinder` relay)** and **Tier Q (sharded QA sweep & single `--draft` `spec` accumulation)**: Follow [references/tier-workflows.md](references/tier-workflows.md) §1–§2.
- **Adversarial Dual-Agent Grill (`Griller ↔ Commander`)**: In **Tier B / C / Q**, spawn a fresh **Griller** (passing `grilling/SKILL.md` or `grill-with-docs/SKILL.md` + pointers). Griller sends batches of **3–5 sharpest unresolved decision questions** per round with code evidence and recommended options; Commander answers decisively from global context/ADRs/evidence via `send_message` (converging within 2–3 rounds to `GRILL_CONVERGED` + **Grill Decision Record**).
- **Advisory Board & Prototypes**: Invoke `six-thinking-hats` for complex cross-role UX/product tradeoffs; dispatch a **Prototyper** for quantitative spikes/benchmarks whenever ≥2 viable options differ in performance, memory, or edge behavior. Update `GLOSSARY.md` and ADRs when decisions crystallize.
- **Planner Publication**: Spawn a fresh **Planner** (strictly isolated from `Griller`'s slot) to self-read `to-spec` + `to-tickets`, send **one single-batch Reverse Check-in**, and upon approval publish via one aggregate script (`gh-issue-ops.mjs`) passing `verify-spec` (without `--draft`).

### Phase 2: Bounded-Context Implementation & Verification
- Dispatch **Worker Pool Implementer subagents** (isolated worktrees, `tdd`, strict WIP `In progress`, mandatory pre-push `git fetch && git rebase`) concurrently for frontier tickets; collect waves concurrently via `conversations:read`. Merge conflict-free branches via Commander's aggregate script (spawn **Merger** only for conflicts), open a Draft PR on first merge (linking closing references for spec + all tickets, and including visual evidence or `[skip-visual: <reason>]` immediately when matching `ui_paths`), and reuse freed same-role slots via `send_message`.
- **Main-Drift Relay, `SPEC_INVALIDATED` Rollback & Forced Handoff**: Delegate any `main`-drift rebase via `send_message` to the owning Implementer/Fixer (never hand-edit conflicts in main context). Enforce direct fixing of discovered pre-existing issues, `SPEC_INVALIDATED` plan-level rollback (2-rollback cap), and mid-flight forced handoff / slot aging ceilings per `references/decision-and-evidence.md` and `references/subagent-relay.md`.
- Once all tickets land, transition spec & tickets to `In review`, run independent **Reviewer** (`code-review`) + **Fixer**, and verify green via `verify-routing` (Dagu Windows + WSL2 Linux when configured, triggering cloud CI only for hard `ci/*` branch protection; otherwise native Actions CI for public repos or `ci-worker` for private repos).

### Phase 3: Mandatory Merge, Post-Merge QA & Federated Downstream Cascade
- **Primary Repo Hard Merge Gate**:
  1. For PRs touching `.github/visual-manifest.toml` `ui_paths`, confirm `gate.yml` visual evidence is green, and on UI parent `spec` closure post the 4-section Visual Closure Brief + delegate gallery updates to `visual-boards` (compression specs and brief format in [references/tier-workflows.md](references/tier-workflows.md) §3).
  2. Whenever a PR undergoes `git rebase origin/<default_branch>` and upstream had new commits, re-verify the affected test subset on the hot worker before merging. Then mark Ready for Review and merge into the dynamically detected default branch (linear `rebase`/`squash` preferred; batch multi-PR waves in one `set -e` script).
  3. **Post-Merge Verification Guard**: Always verify `gh pr view <N> --json state,mergedAt -q '.state == "MERGED"'` (or REST `.merged == true`) **before** closing the primary Issue or setting Status `Done`, then confirm `verify-issue --issue <N> --expect-status Done` (or `verify-spec --spec <N>`) passes.
- **Tier Q Finalization**: Run post-merge final QA verification and advance the QA watermark only on 100% green (`references/tier-workflows.md` §2).
- **Federated Downstream Cascade**: When changes affect `pengj-templates` or any upstream library/subrepo, run `node .agents/skills/autopilot/scripts/discover-dependents.mjs --upstream <owner/repo> --markdown`, dispatch 1 fresh subagent per impacted downstream repo in topological order (`references/cross-repo-topology.md`), and verify every downstream PR is `MERGED`.

### Phase 4: Final Delivery Summary (`wait-what` Style) & Sentinel Closure
Write a concise `wait-what`-style executive summary using repo `GLOSSARY.md` terms:
1. **Goal Up Front**: 1–2 plain sentences stating what this run set out to achieve.
2. **Key Outcomes & Self-Evaluation Audit Trail**: Summarize high-level results (including QA sweep / downstream cascade) and, whenever `Evaluator` reviewed follow-up suggestions or ADRs, list **(a) what was evaluated, (b) verdict (adopted / rejected / escalated), and (c) what changed & merged**. Omit diffs and step-by-step logs; list only truly massive / core-positioning-changing items as human-facing suggestions.
3. **Primary PR & Primary Issue Only**: State the merged primary PR and closed primary Issue (with links/numbers); omit child issues/PRs.
4. **Bi-State Sentinel Closure**: Verify all completion criteria and end with the single bare sentinel line (`AUTOPILOT_DONE` or `AUTOPILOT_CONTINUE:<step_fingerprint>`) per the Bi-State Checkpoint-Resume Protocol above.