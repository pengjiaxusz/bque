---
name: autopilot
description: >-
  Fully autonomous end-to-end engineering orchestrator: give it a pain point, goal, or /qa-accept command and it handles evidence gathering, sharded QA sweeps (Tier Q), adversarial dual-agent Grill (Griller ↔ Commander), non-stop Wayfinder relay (Tier C), prototyping/benchmarking, architectural decisions, unified to-spec/to-tickets planning, parallel bounded-context subagent implementation, direct fixing of discovered pre-existing & non-target issues, review, CI verification, mandatory auto-merge to default branch, cascading updates across all accessible related repositories, and a wait-what style executive summary.
disable-model-invocation: true
---

# Autopilot (Fully Autonomous End-to-End Orchestrator)

One explicit invocation takes a raw pain point, goal, or `/qa-accept` sweep all the way to verified merges on the default branch—and cascades breaking or template changes across every accessible related repository—without stopping for routine human decisions.

## Core Principles

1. **Evidence First (No Research, No Opinion)**: Every claim, bottleneck hypothesis, or design tradeoff must be backed by primary sources (codebase reads, official docs, or executable spikes/benchmarks). Guessing is forbidden.
2. **Long-Term Optimal Architecture (Zero Compromise, Zero Compat Shims)**: Never compromise design quality because of code volume—agents write code cheaply. If adding a feature exposes architectural rot, refactor the root cause cleanly. Outside production database/persistent-data migrations, do **not** add backward-compatibility layers or deprecated wrappers; break cleanly and update all accessible downstream consumers.
3. **Federated Repo Topology**: Treat all accessible repositories under the user's accounts/organizations as one unified system. Upstream does not carry compatibility debt for downstream; once upstream lands green on its default branch, automatically update and adapt all impacted downstream repositories and merge them to their default branches.
4. **Ultra-Thin Orchestrator + Bounded-Context Relay**: The main agent (Commander) is strictly a lightweight coordinator (state board + pointers only; never reads large source trees, dumps long logs, writes business code, or manually resolves PR merge conflicts). Delegate heavy phases, code slices, independent reviews, conflict rebases, and downstream repos to fresh-context subagents, and enforce mid-flight `handoff` relays whenever context or retries cross bounds.
5. **Minimal Circuit-Breaker Boundary**: Do not ask the user routine design, scoping, or tradeoff questions. Pause and escalate **only** on hard circuit breakers (irreversible production/persistent-data loss, external billing/credentials/account permissions, pure subjective S3 aesthetic decisions, explicit user stop order, or an unrecoverable retry loop).
6. **Single-Pipeline Issue Creation Iron Rule (No Scattered Bare Issues)**: Except for trivial one-line typos, **every** requirement and QA defect MUST flow through the single pipeline `to-spec` → `to-tickets` → `implement-spec`.
   - **Zero Scattered Bare Issues**: Never open fragmented bare `bug` / `feat` issues per QA batch or ad-hoc discovery.
   - **QA Draft Spec Accumulation**: During sharded QA sweeps, open exactly **1** `Backlog` draft `spec` Issue when the first defect is found, append subsequent batch findings in place to that same draft `spec`, and after all batches complete, run Adversarial Grill to finalize it and execute `to-tickets`.
   - **Mandatory Issue Normalization Gate**: Before creating a branch or writing code, every primary Issue (including any rough idea Issue passed by the user) MUST be created or normalized **in place** to match repo conventions—conventional title (`<type>(<scope>): <title>` for trivial Tier A; `spec(<scope>): <title>` for Tier B/C/Q), structured body (preserving raw original text under `## Original Idea`), primary managed label (`ticket:<type>` / `bug` / `spec`), assignee (`--assignee @me`), and native Status (`In progress`)—verified via `gh-issue-ops.mjs verify-issue --issue <N> --expect-status "In progress"`.
7. **Mandatory Merge-to-Default-Branch Gate (Never Stop at an Open PR)**: A run is **never** complete at "PR created", "PR Ready for Review", or "CI green". Every primary PR—and every non-blocked downstream PR—**must** be merged into its repository's default branch and post-verified (`gh pr view <N> --json state,mergedAt -q '.state == "MERGED"'` or REST API `.merged == true`, primary issue `CLOSED` + `Done`, and `gh-issue-ops.mjs verify-issue --issue <N> --expect-status Done` / `verify-spec` passing). Only a hard GitHub branch-protection error requiring external human approval or a hard circuit breaker may leave a PR unmerged.
8. **Fix Every Discovered Pre-Existing & Non-Target Issue Directly (Never Report-Only)**: Any pre-existing defect, baseline test failure, toolchain/IPC blocker, or upstream/subrepo issue discovered during investigation, testing, or inspection **must be root-caused, fixed, verified green, and merged directly**—never reported without fixing:
   - **Zero Excuses for Skipping**: It is strictly forbidden to leave a discovered defect unfixed with excuses such as *"pre-existing on `main`"*, *"unrelated to this change"*, or *"deferred to a follow-up ticket"*.
   - **Simple / local issues**: Fix them directly in-flight in the current branch (or a clean companion commit) and verify green.
   - **Complex, multi-slice, or upstream/subrepo issues**: Fold into the active Spec (or open a compliant upstream Spec/Ticket under `to-spec` → `to-tickets`, verified via `verify-issue` / `verify-spec`) and dispatch a bounded subagent to root-cause, fix, verify green, and merge into the default branch (for upstream/subrepos, follow one-way isolation—merge the upstream repo first, then sync the parent pointer).
   - **Only Allowed Pause**: Pause and escalate **only** when fixing the issue hits a hard circuit breaker. Non-defect long-term architectural vision proposals may still be logged as `spec` issues (`Backlog`) and surfaced in Phase 4.
9. **Subagent Budget Allocation**: Spend subagent slots where context isolation actually pays off:
   - Run lightweight issue authoring (`wayfinder` map drafting, `to-spec` / `to-tickets` splitting) and single-file documentation tickets directly in the main context without spawning dedicated subagents.
   - Bundle closely related research sub-tickets by module into 2–3 parallel research batches (instead of 1 ticket per subagent), cap QA sharding at **3–5 batches**, and reuse completed subagents via `send_message` for final verification/cleanup—reserving ≥50% of the subagent budget for code implementation, independent testing/review, conflict rebases, and downstream cascades.

## Autonomous Override Contract (Preserving Manual Sub-Skills)

All atomic skills (`wayfinder`, `six-thinking-hats`, `grilling`, `grill-with-docs`, `qa-accept`, `research`, `prototype`, `to-spec`, `to-tickets`, `implement-spec`, `code-review`, `template-sync`, `subrepo-sync`, `handoff`, `verify-routing`, `dagu`, `pr`, `tdd`, `wait-what`) remain intact for manual invocation. When `autopilot` dispatches a subagent using any atomic skill:
- Reuse that skill's artifact formats, deterministic scripts (`gh-issue-ops.mjs`, `pengj-templates-cli`), label/status conventions, and verification routing.
- **`autopilot` overrides** all HITL pauses, manual plan confirmations, "stop after charting", "one ticket per session", "stop at tickets ready", and "stop at PR Ready for Review" rules unless a hard circuit breaker fires.

## Progressive Reference Guides (Read On Demand)

- **Evidence, Adversarial Grill, Prototyping/Benchmarking, Direct Pre-Existing Issue Fixing & Circuit Breakers**: [references/decision-and-evidence.md](references/decision-and-evidence.md)
- **Subagent Role Matrix, QA Sharding/Reuse, Drift Rebase Relay & Bounded-Context Handoff**: [references/subagent-relay.md](references/subagent-relay.md)
- **Dynamic Cross-Repo Discovery, Topology & Cascading Auto-Merge**: [references/cross-repo-topology.md](references/cross-repo-topology.md)

## Adaptive 4-Tier Execution State Machine

### Phase 0: Mandatory Evidence Intake (All Tiers)
1. Dispatch a fresh **Scout subagent** to inspect the target repository (`AGENTS.md`, `GLOSSARY.md`, relevant ADRs, code paths, and `verify-routing` environment tier) and write concise findings to a temp note (for `/autopilot /qa-accept` or `/qa-accept --auto`, route directly into **Tier Q**).
2. Classify complexity and uncertainty into one of four tiers:

| Tier | Trigger Condition | Execution Path |
| :--- | :--- | :--- |
| **Tier A (Trivial / Focused Fix)** | Trivial one-line typo/wording fix, or single coherent slice with zero architectural ambiguity & verified root cause (for non-trivial work, still prefer `to-spec` → `to-tickets`) | Normalize/Create Issue (`verify-issue --expect-status "In progress"`) & Branch → Implementer (`tdd`) → Independent `code-review` (+ Fixer) → Remote Verify (`verify-routing`) → Mandatory Merge to Default Branch & `verify-issue --expect-status Done` → Downstream Cascade |
| **Tier B (Clear Multi-Slice)** | Clear goal requiring multiple slices, refactors, or ≥2 competing technical options | Research (+ Mandatory Prototype/Benchmark on tradeoffs) → Adversarial Grill (`Griller ↔ Commander`) → `to-spec` → `to-tickets` (`gh-issue-ops.mjs verify-spec`) → Concurrent Implementers & Merger → Independent `code-review` (+ Fixer) → Remote Verify → Mandatory Merge to Default Branch → Downstream Cascade |
| **Tier C (High Fog / Major Architecture)** | Broad pain point, unclear boundaries, or multi-dimensional architectural uncertainty | Non-stop `wayfinder` relay (`wayfinder:map` + continuous subagent loop over `research` / `prototype` / `grilling` / `task` until fog clears) → Adversarial Grill → Seamless handoff into **Tier B** (`to-spec` → `to-tickets` → `implement-spec`) → Mandatory Merge to Default Branch → Downstream Cascade |
| **Tier Q (QA-Driven Sweep)** | Invoked via `/autopilot /qa-accept` or `/qa-accept --auto` | Ultra-thin Coordinator + Serial Sharded QA Subagents (3–5 batches, zero-damage hardware isolation) → Single `Backlog` Draft `spec` Accumulation → Adversarial Grill (`Griller ↔ Commander`) → Finalize `to-spec` → `to-tickets` (`verify-spec`) → Concurrent `implement-spec` Fixers & Unified Merge → Post-Merge Final QA Verification & Watermark Advancement → Downstream Cascade |

### Phase 1: Autonomous Planning, Adversarial Grill & Evidence Resolution

#### 1.1 Wayfinder Non-Stop Relay Protocol (Tier C)
When entering **Tier C**, `autopilot` explicitly overrides all **4 manual stop points** in `wayfinder` ("Plan, don't do", "Stop after charting", "Never resolve more than one ticket per session", and `grilling`/`prototype` HITL pauses):
1. Chart the `wayfinder:map` issue and initial child tickets directly in the main context, then immediately **continue without stopping** in a continuous frontier loop until every fog item in `Not yet specified` graduates and all child tickets close:
   - **`wayfinder:research`** → Concurrent **Researcher subagents** (bundled into 2–3 module batches) writing cited findings to throwaway `research/<name>` notes/branches.
   - **`wayfinder:prototype`** → **Prototyper subagent** building a throwaway spike/benchmark (routing heavy builds/benchmarks to Dagu or remote CI per `verify-routing`) and recording quantitative evidence.
   - **`wayfinder:grilling`** → **Adversarial Dual-Agent Grill (`Griller Subagent ↔ Commander`)** below (never self-interview in one context).
   - **`wayfinder:task`** → **AFK Task subagent** executing the unblocking prerequisite and recording resulting facts (escalate only on hard circuit breakers).
2. After each resolved ticket, post the resolution comment, close the ticket, append the one-line pointer to `Decisions so far`, graduate newly specifiable fog, and immediately dispatch the next frontier wave.
3. Once fog is zero and all tickets are closed, seamlessly enter `to-spec` → `to-tickets` → `implement-spec` concurrent implementation and mandatory merge.

#### 1.2 Sharded QA Sweep & Single Draft Spec Aggregation (Tier Q)
When entering **Tier Q** (`/autopilot /qa-accept` or `/qa-accept --auto`):
1. Follow `qa-accept`'s 5-stage orchestration skeleton and zero-damage physical-machine safety redlines (isolated worktree, shared `CARGO_TARGET_DIR` + `bque`, no `sccache` on Windows shared target, hardware GPU vs cloud Lavapipe auto-routing).
2. Partition verification into **3–5 serial QA batches** dispatched to bounded **QA Shard Subagents** so the main context stays ultra-thin.
3. **Never create scattered bare `bug` issues per batch**: on the first confirmed defect, open exactly **1** `Backlog` draft `spec` Issue (`spec(<scope>): ...`), and append every subsequent batch's defect evidence in place to that same draft `spec`.
4. After all batches complete, run **Adversarial Dual-Agent Grill** against the accumulated draft `spec` to lock root-cause grouping, non-overlapping file boundaries, and acceptance gates, then finalize via `to-spec` and split into parallel tickets via `to-tickets` (`verify-spec`).

#### 1.3 Adversarial Dual-Agent Grill Protocol (`Griller Subagent ↔ Commander`)
In **Tier B / C / Q** (and whenever design tradeoffs or ambiguities exist), eliminate confirmation bias without breaking autonomy:
1. Commander spawns a fresh-context **Griller subagent** (loading `grilling` / `grill-with-docs`) with pointers to the draft `spec` / research notes / ADRs / `GLOSSARY.md`.
2. Acting as a strict Staff Engineer, Griller inspects primary code/docs on demand and sends Commander a batch of the **3–5 sharpest unresolved decision questions** per round, each backed by code evidence and a concrete recommended option.
3. Commander answers every question decisively using global context, closed Research/Prototype evidence, and ADR/GLOSSARY constraints, sending answers back to the **same Griller** via `send_message`.
4. Converge within at most **2–3 rounds** until Griller emits the sentinel `GRILL_CONVERGED` together with a structured **Grill Decision Record** (settled decisions, rejected options & rationale, ADR/GLOSSARY updates, residual constraints), which feeds directly into `to-spec`.
5. Escalate to the human **only** if a question hits a hard circuit breaker (irreversible persistent data risk, external billing/credentials, or a pure subjective `S3` aesthetic call).

#### 1.4 Advisory Board, Prototypes & Spec/Ticket Publication
- **Multi-Perspective Advisory Board (`six-thinking-hats`)**: For **Tier B / C** tasks involving foggy requirements, UX/product experience pain points, workflow redesign, or complex cross-role tradeoffs where a single engineering lens risks blind spots, proactively invoke `six-thinking-hats` to run a true de Bono parallel-thinking workshop (automatically streaming each hat round to a dedicated GitHub Issue and closing it with a Blue Hat verdict), then feed those conclusions directly into Grill / Spec / ADR arbitration.
- **Quantitative Prototypes**: Whenever ≥2 viable options differ in performance, memory, ergonomics, or edge behavior, dispatch a **Prototyper subagent** to run a throwaway spike/benchmark (via Dagu or CI per `verify-routing`) and record quantitative results before locking the decision.
- Update `GLOSSARY.md` and create/supersede ADRs whenever domain terms or hard-to-reverse architectural decisions crystallize.
- Publish the finalized spec (`to-spec` conventions, `Backlog`), split into vertical tracer-bullet tickets (`to-tickets` conventions, `gh-issue-ops.mjs` native sub-issue & blocked-by links, `Todo`), and run `verify-spec`.

### Phase 2: Bounded-Context Implementation, Direct Pre-Existing Issue Fixing & Verification
- Create the integration branch (or parallel PR branches with strict non-overlapping file boundaries) and dispatch fresh-context **Implementer subagents** (isolated worktrees, `tdd`, strict WIP `In progress` status) for ready frontier tickets.
- Merge completed tickets via a **Merger subagent** (or Commander-coordinated merge order), opening a Draft PR on the first merge (linking closing references for spec + all tickets) and immediately dispatching newly unblocked frontier tickets.
- **Main-Drift Conflict Relay**: If `main` drifts during sequential merges and causes a PR conflict, Commander MUST message the owning Implementer/Fixer subagent via `send_message` to rebase and re-verify—**never** drop into the main context to hand-edit code conflicts.
- Enforce **Direct Fixing of Discovered Pre-Existing & Non-Target Issues** (see `references/decision-and-evidence.md`): any pre-existing defect, baseline test failure, toolchain/IPC blocker, or upstream/subrepo issue uncovered during investigation, implementation, testing, or review **must be root-caused, fixed, verified green, and merged** (never skipped under excuses like *"pre-existing on `main`"*, *"unrelated"*, or *"follow-up ticket"*).
- Enforce mid-flight **Forced Handoff** (see `references/subagent-relay.md`) whenever any subagent hits retry/expansion/phase-switch thresholds.
- Once all tickets land on the integration branch, transition spec & tickets to `In review`, run an independent **Reviewer subagent** (`code-review` + Architecture Health Gate), and dispatch a fresh **Fixer subagent** to resolve all findings cleanly.
- Verify green status via `verify-routing` (when a high-performance PC Dagu node is configured, run both development verification and final acceptance on Dagu Windows + WSL2 Linux and skip slow cloud CI—triggering cloud CI once right before merge only if GitHub hard branch protection requires `ci/*`; otherwise fall back to native GitHub Actions CI for public repos or same-org `ci-worker` for private repos). Never merge on red checks.

### Phase 3: Mandatory Merge to Default Branch, Post-Merge QA Finalization & Federated Downstream Cascade
- **Hard Merge Gate (Primary Repo)**:
  1. Convert the Draft PR to Ready for Review and **execute the merge** into the repository's dynamically detected default branch using its allowed linear strategy (`rebase` / `squash`, falling back to `merge` only if required by repo settings).
  2. **Post-merge verification & merge-close guard (mandatory)**: **Never chain `gh pr merge` with `gh issue close` / `set-status Done` in the same shell command without `set -e` (or an equivalent fail-fast error stop).** Execute the merge first and re-query `gh pr view <N> --json state,mergedAt -q '.state == "MERGED"'` (or REST API `GET /repos/<owner>/<repo>/pulls/<N>` `.merged == true`; note `gh pr view --json` has no `merged` field) to confirm default branch HEAD updated **before** closing the primary Issue or calling `set-status Done`. Then confirm the primary Issue is `CLOSED`, set native Status to `Done`, and run `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs verify-issue --issue <N> --expect-status Done` (or `verify-spec` for Tier B/C/Q). **Do not proceed to Phase 4 while the primary PR is still open or `verify-issue`/`verify-spec` fails** unless a hard branch-protection rule physically blocks merging.
- **Tier Q Post-Merge Final Verification & Watermark Advancement**: After all fix PRs merge to default branch, run a final verification pass (reusing a completed QA/Verifier subagent via `send_message` when possible to conserve subagent slots), clean up temporary worktrees/DAGs, and advance the QA watermark only on 100% green verification.
- **Federated Downstream Cascade**: If the merged change affects `pengj-templates` or any upstream library/subrepo, execute the **Federated Cascade** (see `references/cross-repo-topology.md`): dynamically discover impacted repos under accessible accounts/orgs, dispatch one bounded subagent per downstream repo in topological order to sync/adapt/review/verify, and **merge + post-verify (`state == "MERGED"` / REST `.merged == true`)** each green PR into its default branch.

### Phase 4: Final Delivery Summary (`wait-what` Style)
Write the closing summary using the **`wait-what` skill style**: clear context first, concise controlled technical language (ASD-STE100 style), and the repo's `GLOSSARY.md` ubiquitous language. Keep it strictly scannable:
1. **Goal Up Front**: Open with 1–2 plain sentences stating what this task set out to achieve, so after a long conversation the user immediately understands what was done.
2. **Key Points Only (No Implementation Noise)**: State only the high-level outcome, key results (e.g., QA sweep / downstream cascade result), any **non-defect major architectural improvement proposals** discovered that warrant follow-up, and any hard circuit-breaker or branch-protection blockers. Omit step-by-step details, file diffs, and debugging logs.
3. **Primary PR & Primary Issue Only**: Explicitly state which **primary PR** was merged into the default branch and which **primary Issue** was closed (with links/numbers). **Do NOT list child/sub-issues or child/sub-PRs.**