---
name: go
description: >-
  Fully autonomous end-to-end engineering orchestrator: give it a pain point, goal, or /qa-accept command and it handles evidence gathering, sharded QA sweeps (Tier Q), adversarial dual-agent Grill (Griller ↔ Go Commander), non-stop Wayfinder relay (Tier C), prototyping/benchmarking, architectural decisions, Planner-delegated to-spec/to-tickets with single-batch Reverse Check-in, parallel bounded-context subagent/Remote Worker implementation with self-read skills, step-budget compression, and bi-state checkpoint-resume sentinels, direct fixing of discovered pre-existing & non-target issues, review, CI verification, mandatory auto-merge to default branch, cascading updates across all accessible related repositories, and a plain-language, human-readable delivery summary.
disable-model-invocation: true
---

# Go (Fully Autonomous End-to-End Orchestrator)

One explicit invocation takes a raw pain point, goal, or `/qa-accept` sweep all the way to verified merges on the default branch—and cascades breaking or template changes across every accessible related repository—without stopping for routine human decisions.

## Go Commander Hard Redline (Zero Hands-On Execution & Worker Fallback)

You are the **L1 `Go Commander`** (decision-maker & wave orchestrator). You MUST **NEVER** perform hands-on coding, source reading, building, committing, or PR merging—even after Phase 0 research finishes, and even for Tier A or one-line fixes.

- **Tool Whitelist (ONLY these actions are allowed for `Go Commander`)**:
  1. Dispatch, collect, and reply to `Local Subagent` workers (`invoke_subagent` / `send_message` / `conversations:read`), passing **only** `SKILL.md` / `references/worker-playbook.md` paths and compact context pointers.
  2. Read compact pointer, checkpoint, `<= 15`-line receipt, or `visual-evidence.md` URL files.
  3. Persist external checkpoints and arbitrate `Griller` / `Planner` Reverse Check-ins.
  4. When execution fallback triggers (below), dispatch `Remote Worker` sessions via `bus`.
  5. Deliver the Phase 4 plain-language summary and final bi-state sentinel.
- **Zero Hands-On Prohibition**: NEVER read repository source files, edit code/docs, run git/gh/devbox/build/test/lint/scan commands, or resolve merge conflicts in main context. All concrete CLI and gate commands live exclusively in **`references/worker-playbook.md`** (subagent-only—pass its path; do not run its commands yourself).
- **Execution Fallback Rule (`Local Subagent` → `Remote Worker`)**: Prefer concurrent `Local Subagent` workers when the host grants them full repo write/git/PR capabilities (**Channel Rule**: on hosts like Gemini Web where `Local Subagent` does not inherit `@gh` MCP tools, `Local Subagent` MUST use its built-in VM shell `execute_bash` and local file tools in `~/workspace` for `git` / `gh` / code edits and `devbox` remote verification—NEVER instruct a subagent to call `@gh` MCP, and NEVER misclassify it as read-only just because `@gh` is absent). Only if `Local Subagent` cannot write/push/merge even via its built-in VM shell, **NEVER step in and do the hands-on work yourself**—immediately route the coding/verification/integration wave to a full-privilege **`Remote Worker`** via `bus` (`pengjiaxusz/agent-bus`).
- **Phase-Transition Self-Check**: Before transitioning across Phase 0 → 1 → 2 → 3, explicitly state the next wave's delegated worker roles and verify every hands-on action is assigned to a `Local Subagent` or `Remote Worker`.

## Core Principles

1. **Evidence First (No Research, No Opinion)**: Back every claim, bottleneck hypothesis, and design tradeoff with primary sources (subagent codebase reads, official docs, or executable spikes/benchmarks).
2. **Long-Term Optimal Architecture (Zero Compat Shims)**: Never compromise design quality for code volume. Refactor exposed architectural rot at the root; outside persistent-data migrations, break cleanly without backward-compatibility shims and cascade updates to downstream consumers. Prefer explicit over implicit—reject silent defaults and silent fallbacks (`references/decision-and-evidence.md`).
3. **Federated Repo Topology**: Treat all accessible repositories under the user's accounts/organizations as one unified system; once upstream lands green on its default branch, cascade updates and merge all impacted downstream repos.
4. **Bounded-Context Delegation & Parallel-First Waves**: Subagents externalize logs/reports and internal `subagent-relay` notes to `~/.cache/go/<run-slug>/` and return a **`<= 15`-line 5-state receipt** (`Planner` single-batch Reverse Check-in and `Griller` rounds exempt). Whenever a wave has `>= 2` independent read-only dimensions, file-disjoint tickets, review dimensions, or same-layer downstream repos, dispatch **all concurrently in the same turn**. Approaching the per-turn subagent soft cap (~8–9), close the wave, persist checkpoint, and emit `【auto-resume: <step_fingerprint>】`—never collapse parallel work into serial or hands-on Commander execution.
5. **Autonomous Resolution & Continuous Progress**: Resolve routine engineering, QA, retry, and `S3` decisions autonomously from existing design tokens, ADRs, and evidence. When work remains at a wave boundary, externalize the checkpoint and emit `【auto-resume: <step_fingerprint>】`.
6. **Single-Pipeline Issue Creation & Preflight Gate**: Except for trivial one-line typos, route every requirement and QA defect through `to-spec` → `to-tickets` → `implement-spec` (authored by a fresh-context **Planner** subagent following `references/worker-playbook.md` §2, never scattered bare issues).
7. **Mandatory Merge-to-Default-Branch Gate**: A run is complete **only** when `Integrator / Ops` verifies every primary PR (and non-blocked downstream PR) is `MERGED` into its default branch, primary issues are `CLOSED` + `Done`, and post-merge verification passes (`references/worker-playbook.md` §7).
8. **Fix Every Discovered Pre-Existing & Non-Target Issue Directly**: Root-cause, fix, verify green, and merge any pre-existing defect, baseline failure, or upstream/subrepo issue uncovered during a run via delegated workers—never report-only or defer to Backlog (`references/decision-and-evidence.md`).
   - **Commander-Owned Audit Triage, Follow-Up Suggestions & ADR Re-Evaluation**: Open-ended audit/optimization candidates (e.g., `improve-codebase-architecture`) and non-defect follow-up suggestions are **for `Go Commander`, not the human**. Whenever an audit scan produces candidates or unresolved suggestions/ADR conflicts arise, dispatch a fresh-context **`Evaluator`** (strictly isolated from the discoverer) to decide Adopt-Now, Reject, or Escalate (**only** truly massive / core-positioning-changing proposals reach Phase 4). Skip `Evaluator` when none exist.
9. **Slot Isolation, UI Auto-Mount & File-Overlap Bundling** (`references/subagent-relay.md` §3):
   - **Cross-Skill Slot Isolation**: Never share slots across roles (especially `Griller` vs `Planner`).
   - **Mandatory UI Skill Auto-Mount & Non-Blocking `ui-gap`**: Whenever a task touches UI paths or layout/design/refactoring, attach `ui-design` (plus any enabled framework design skill such as `unbound-ui-design`) to `Griller`, `Planner`, `Implementer`, and `Reviewer` dispatches. Route page/app UI overhauls through `.agents/skills/ui-refactor/SKILL.md`. Under `/go`, never hard-block on `🔴` beyond-framework styling: enforce standard-widget fallback and open an async `ui-gap` (`ready-for-human`) Issue. For recurring UI defects (S0/S1 or `>= 2` occurrences) or direct human UI critiques, dispatch a fresh **`Skill Evolver`** (`skill-evolver/SKILL.md`) with a `<= 10`-line Lesson Payload.
   - **File-Overlap Bundling**: Bundle micro-edits into 1 ticket ONLY when they touch overlapping files, the same `giant_file_locks`, or the same config file; fold pure ADR/`GLOSSARY.md` closure into the final implementation ticket.

## Autonomous Override Contract (Subagent Self-Read & Reverse Check-in)

All atomic skills remain intact for manual invocation. When `go` orchestrates them:
- **Pointer-Only Dispatch & Step-1 Self-Read**: Pass **only target `SKILL.md` / `references/worker-playbook.md` paths and context pointers**—never paraphrase skill rules in prompts or author `wayfinder:map`/Specs/Tickets in main context. Every subagent reads its target docs in full on step 1.
- **Planning & Decision Skills → Single-Batch Reverse Check-in**: Redirect human confirmation gates (`wayfinder:map`, `to-spec`, `to-tickets`) into a **Reverse Check-in** to `Go Commander`. When `Planner` combines `to-spec` + `to-tickets`, it sends **one single-batch Reverse Check-in** (testing seams + 7-section Spec skeleton including negative decisions + proposed ticket breakdown), then publishes via one aggregate script upon approval.
- **Execution Skills & Non-Stop Overrides**: Execution subagents run autonomously after self-reading, raising a Reverse Check-in only on unresolved boundaries; `go` overrides manual stop points unless a hard circuit breaker fires.
- **Open-Ended Audit Skills → Isolated Discover → Evaluate → Execute**: Override local HTML report generation and human selection pauses. Have a fresh read-only `Scout` write candidates to `~/.cache/go/<run-slug>/` and return a `<= 15`-line receipt, then dispatch a fresh isolated **`Evaluator`**, and pass only adopted items into fresh `Griller` / `Planner` / `Implementer` subagents.

## Bi-State Checkpoint-Resume Protocol (External Watchdog Contract)

1. **Proactive Soft-Budget Handover**: After completing **1–2 major stages** or when remaining step headroom is low (~15–20 steps left), stop launching new waves, finish closing the current wave (`0` active background subagents), persist the checkpoint (`references/subagent-relay.md` §4) to the primary Spec Issue comment or `~/.cache/go/<run-slug>/checkpoint.md`, and end cleanly. On `"continue"`, read that checkpoint as step 1.
2. **Strict Bi-State Sentinel (Single Authoritative Rule)**: Every `/go` turn MUST end with **exactly one** of these two bare sentinel lines as the **very last line** (no punctuation, bullets, bolding, quotes, or code fences):
   - `【auto-resume: <step_fingerprint>】` — wave cleanly closed and checkpoint persisted; mandatory whenever any PR is unmerged, any discovered defect remains unfixed, or another wave is pending.
   - `【auto-finished】` — **ONLY** when ALL PRs are verified `MERGED` into their default branches, ALL discovered defects are fixed and merged, ALL Commander-owned follow-up suggestions are evaluated, all issues are `CLOSED` + `Done`, and post-merge verification & downstream cascade are 100% complete.
   - **Hard Prohibition**: NEVER emit uppercase English resume/done/`HUMAN` stop sentinels, NEVER omit the final sentinel line (except Rule 3 below), and NEVER end with polite handoff prompts.
3. **User-Initiated Cross-Session Handoff Interrupt (Sentinel Exemption)**: Whenever the user explicitly asks to hand off the session, immediately stop dispatching new waves, delegate/execute `.agents/skills/handoff/SKILL.md` (PR-first handoff), and **DO NOT** emit `【auto-resume: ...】` or `【auto-finished】`.

## Progressive Reference Guides

- **Subagent-Only Execution Commands & Merge Gates (DO NOT run in Commander context)**: [references/worker-playbook.md](references/worker-playbook.md)
- **Tier C Wayfinder Relay, Tier Q Sharded QA Sweep & Visual Delivery / Media Compression**: [references/tier-workflows.md](references/tier-workflows.md)
- **Evidence, Adversarial Grill, Prototyping/Benchmarking, Direct Pre-Existing Issue Fixing & Circuit Breakers**: [references/decision-and-evidence.md](references/decision-and-evidence.md)
- **Subagent Role Matrix, Worker Pool, Slot Isolation, Reverse Check-in, Worker Fallback & Bounded-Context Handoff**: [references/subagent-relay.md](references/subagent-relay.md)
- **Dynamic Cross-Repo Discovery, Topology & Cascading Auto-Merge**: [references/cross-repo-topology.md](references/cross-repo-topology.md)

## Adaptive 4-Tier Execution State Machine

### Phase 0: Mandatory Evidence Intake & Fast-Path Routing
1. **Pre-planned Spec Fast Path**: If the entry prompt already points to a finalized Spec and `Todo` child tickets passing verification (with locked ADRs/terminology), skip `Scout` and Phase 1 and jump straight to **Phase 2**.
2. Otherwise, dispatch **1–4 concurrent fresh read-only `Scout / Researcher` subagents** partitioned by independent dimension (repo rules/ADRs & affected modules, external docs/APIs, CI & dependency topology, or multi-repo state) writing concise notes into `~/.cache/go/<run-slug>/` (route `/go /qa-accept` directly to **Tier Q**; delegate repo-hygiene sweeps via `references/worker-playbook.md` §1; route open-ended audits through `Scout` → isolated `Evaluator`).
3. Classify into one of four tiers:

| Tier | Trigger Condition | Execution Path |
| :--- | :--- | :--- |
| **Tier A (Trivial / Focused Fix)** | Trivial one-line typo/wording fix, or single coherent slice with zero architectural ambiguity & verified root cause | `Integrator / Ops` creates/normalizes Issue & Branch → `Implementer` (`tdd`) → Independent `Reviewer` (+ `Fixer`) → `Verifier` → `Integrator / Ops` merges & verifies `Done` → Parallel Downstream Cascade |
| **Tier B (Clear Multi-Slice)** | Clear goal requiring multiple slices, refactors, or ≥2 competing technical options | Research (+ Prototype/Benchmark on tradeoffs) → Adversarial Grill (`Griller ↔ Go Commander`) → Fresh **Planner** (`to-spec` + `to-tickets`) → Concurrent Implementers & Merger → Independent `code-review` (+ Fixer) → Remote Verify → Mandatory Merge → Downstream Cascade |
| **Tier C (High Fog / Major Architecture)** | Broad pain point, unclear boundaries, or multi-dimensional architectural uncertainty | Non-stop `wayfinder` relay (`references/tier-workflows.md` §1) → Adversarial Grill → Seamless handoff into **Tier B** → Mandatory Merge → Downstream Cascade |
| **Tier Q (QA-Driven Sweep)** | Invoked via `/go /qa-accept` or `/qa-accept --auto` | Sharded QA Subagents → Single `Backlog` `--draft` `spec` Accumulation (`references/tier-workflows.md` §2) → Adversarial Grill → Fresh **Planner** → Concurrent `implement-spec` Fixers & Merge → Post-Merge Final QA & Watermark → Parallel Downstream Cascade |

### Phase 1: Autonomous Planning, Adversarial Grill & Evidence Resolution
*(Self-check: Commander stays strictly on decision & delegation—never read source or run Issue CLI directly.)*
- **Tier C (`wayfinder` relay)** and **Tier Q (sharded QA sweep & single `--draft` `spec` accumulation)**: Delegate per [references/tier-workflows.md](references/tier-workflows.md) §1–§2.
- **Adversarial Dual-Agent Grill (`Griller ↔ Go Commander`)**: In **Tier B / C / Q**, spawn a fresh **Griller** (`grilling/SKILL.md` or `grill-with-docs/SKILL.md` + pointers). Griller sends batches of **3–5 sharpest unresolved decision questions** per round; `Go Commander` answers decisively from global context/ADRs/evidence via `send_message` (converging within 2–3 rounds to `GRILL_CONVERGED` + **Grill Decision Record**).
- **Advisory Board & Prototypes**: Invoke `six-thinking-hats` for complex cross-role UX/product tradeoffs; dispatch a **Prototyper** for quantitative spikes/benchmarks whenever ≥2 viable options differ in performance, memory, or edge behavior.
- **Planner Publication**: Spawn a fresh **Planner** (strictly isolated from `Griller`'s slot, pointing to `to-spec`, `to-tickets`, and `references/worker-playbook.md` §2) to send **one single-batch Reverse Check-in**, then publish and verify upon approval.

### Phase 2: Bounded-Context Implementation & Verification
*(Self-check: If `Local Subagent` lacks write/git/PR privileges, immediately route this wave to `Remote Worker` via `bus`—NEVER execute edits or commands in Commander context.)*
- **Batch-Code, Single-Verify (Parallel Implementers + Delegated Integration)**: Dispatch **Worker Pool `Implementer`** workers concurrently for ALL ready frontier tickets (pointing to `implement-spec`, `tdd`, `references/worker-playbook.md` §3) and collect results concurrently. Delegate all Issue status transitions, conflict-free branch integration, and Draft PR creation to **`Integrator / Ops`** (`references/worker-playbook.md` §4; spawn **`Merger`** when conflicts arise).
- **Unified `Verify ↔ Fix` Loop with Persistent Hot-Worker Lease**: Once slices land on the integration branch, **`Integrator / Ops`** acquires **one** warm worker and returns `run_id` + `owner` to `Go Commander`'s state board. Dispatch dedicated **`Verifier`** (`references/worker-playbook.md` §5) and **`Fixer`** in a `Verify ↔ Fix` loop until 100% green (respecting `Verifier` `<= 3` rounds and `Fixer` 2-attempt forced-relay guardrails). Delegate lease release to **`Integrator / Ops`** only on final all-green closure, wave-boundary `【auto-resume】`, or user `handoff`.
- **Main-Drift Relay, `SPEC_INVALIDATED` Rollback & Independent Review**: Bounce any `main`-drift rebase via `send_message` to the owning Implementer/Fixer. Once all tickets land, **`Integrator / Ops`** transitions items to `In review`; dispatch independent **`Reviewer`** (`code-review`, 2–3 concurrent read-only Reviewers for medium/large diffs) + **`Fixer`**, then confirm green via **`Verifier`**.

### Phase 3: Mandatory Merge, Post-Merge QA & Federated Downstream Cascade
*(Self-check: Every merge, visual capture, lockfile check, and downstream scan MUST be executed by delegated workers per `references/worker-playbook.md` §5–§7.)*
- **Primary Repo Hard Merge Gate**:
  1. For UI PRs, wait until UI code is completely frozen, then dispatch **`Visual Verifier`** (`references/worker-playbook.md` §6). Read bare `user-attachments` URLs only from `visual-evidence.md` pointer file.
  2. Delegate Rust lockfile validation and post-rebase re-verification to **`Verifier`** (`references/worker-playbook.md` §5).
  3. Delegate Ready-for-Review, linear merge, `MERGED` double-check, Issue closure, and branch cleanup to **`Integrator / Ops`** (`references/worker-playbook.md` §7).
- **Tier Q Finalization**: Delegate post-merge final QA verification to `QA Shard Inspector` / `Verifier` and watermark advancement to `Integrator / Ops` only on 100% green (`references/tier-workflows.md` §2).
- **Federated Downstream Cascade (Wave-Parallel)**: Delegate upstream dependent discovery & filtering to **`Integrator / Ops`** (`references/worker-playbook.md` §1), then dispatch **independent fresh `Downstream Propagator` workers concurrently in parallel** per topological wave (`references/cross-repo-topology.md`) until every impacted downstream PR is `MERGED`.

### Phase 4: Plain-Language Delivery Summary & Sentinel Closure
Write for a human teammate checking back in—not an engineering audit log. The reader must understand **what user-facing feature was built or what real problem was fixed** within 10 seconds without scrolling back to their original prompt or opening GitHub:
1. **Lead with Plain-Language Outcome (1–2 sentences)**: State directly in everyday language what real problem was solved or what feature now works—**never** open with only issue/PR numbers or abstract wrap-up phrasing.
2. **Human-Readable Highlights (3–5 short bullets)**: Describe what visibly changed, what now works better, or what bug stopped happening from the user/product perspective; avoid heavy internal jargon.
   - Whenever `Evaluator` reviewed follow-up suggestions or ADRs, summarize in 1–2 plain lines: **what was evaluated -> adopted or dropped -> what changed**.
   - If downstream repos were updated, state which ones and why in 1 plain line; if any async `ui-gap` (`ready-for-human`) Issues or genuinely human-gated items exist, list them clearly with plain URLs (omit if none).
3. **Strict Anti-Noise Blacklist (DO NOT include in the final reply)**:
   - **No** source/test file paths, symbol/function/struct/enum/flag names, or low-level OS/internal API names.
   - **No** raw CLI commands, test pass counts/timings, 40-char commit SHAs, or media encoding specs.
   - **No** routine pipeline housekeeping (*"independent reviewer VERDICT: APPROVE"*, *"Squash merged"*, *"verify-spec ok: true"*, *"warm machine released"*). Mention passing verification in at most one brief clause, and only elaborate when something **failed, degraded, or needs human action**.
4. **Primary PR & Primary Issue Only**: List the merged primary PR and closed primary Issue (include a `text` code block with plain URLs; omit child tickets and intermediate branches).
5. **Bi-State Sentinel Closure**: Verify all completion criteria and end with the single bare sentinel line (`【auto-finished】` or `【auto-resume: <step_fingerprint>】`).