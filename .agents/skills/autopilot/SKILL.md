---
name: autopilot
description: >-
  Fully autonomous end-to-end engineering orchestrator: give it a pain point or goal and it handles evidence gathering, prototyping/benchmarking, architectural decisions, spec/ticket planning, parallel bounded-context subagent implementation, side-issue triage, review, CI verification, mandatory auto-merge to default branch, cascading updates across all accessible related repositories, and a wait-what style executive summary.
disable-model-invocation: true
---

# Autopilot (Fully Autonomous End-to-End Orchestrator)

One explicit invocation takes a raw pain point or goal all the way to verified merges on the default branch—and cascades breaking or template changes across every accessible related repository—without stopping for routine human decisions.

## Core Principles

1. **Evidence First (No Research, No Opinion)**: Every claim, bottleneck hypothesis, or design tradeoff must be backed by primary sources (codebase reads, official docs, or executable spikes/benchmarks). Guessing is forbidden.
2. **Long-Term Optimal Architecture (Zero Compromise, Zero Compat Shims)**: Never compromise design quality because of code volume—agents write code cheaply. If adding a feature exposes architectural rot, refactor the root cause cleanly. Outside production database/persistent-data migrations, do **not** add backward-compatibility layers or deprecated wrappers; break cleanly and update all accessible downstream consumers.
3. **Federated Repo Topology**: Treat all accessible repositories under the user's accounts/organizations as one unified system. Upstream does not carry compatibility debt for downstream; once upstream lands green on its default branch, automatically update and adapt all impacted downstream repositories and merge them to their default branches.
4. **Ultra-Thin Orchestrator + Bounded-Context Relay**: The main agent is strictly a lightweight coordinator (state board + pointers only; never reads large source trees, dumps long logs, or writes business code directly). Delegate heavy phases, code slices, independent reviews, and downstream repos to fresh-context subagents, and enforce mid-flight `handoff` relays whenever context or retries cross bounds.
5. **Minimal Circuit-Breaker Boundary**: Do not ask the user routine design, scoping, or tradeoff questions. Pause and escalate **only** on hard circuit breakers (irreversible production/persistent-data loss, external billing/credentials/account permissions, or an unrecoverable retry loop).
6. **Mandatory Issue Normalization Gate (All Tiers, Including Existing Idea Issues)**: Before creating a branch or writing code, every primary Issue (including any rough idea Issue passed by the user) MUST be created or normalized **in place** to match repo conventions—conventional title (`<type>(<scope>): <title>` for Tier A; `spec(<scope>): <title>` for Tier B/C), structured body (preserving raw original text under `## Original Idea`), primary managed label (`ticket:<type>` / `bug` / `spec`), assignee (`--assignee @me`), and native Status (`In progress`)—verified via `gh-issue-ops.mjs verify-issue --issue <N> --expect-status "In progress"`.
7. **Mandatory Merge-to-Default-Branch Gate (Never Stop at an Open PR)**: A run is **never** complete at "PR created", "PR Ready for Review", or "CI green". Every primary PR—and every non-blocked downstream PR—**must** be merged into its repository's default branch and post-verified (`merged == true`, primary issue `CLOSED` + `Done`, and `gh-issue-ops.mjs verify-issue --issue <N> --expect-status Done` / `verify-spec` passing). Only a hard GitHub branch-protection error requiring external human approval or a hard circuit breaker may leave a PR unmerged.
8. **Opportunistic Side-Issue Triage**: When non-target issues are discovered mid-run:
   - **Simple / low-risk issues**: Fix them directly in-flight (do not punt to backlog).
   - **Complex but bounded issues**: Open a compliant child/follow-up issue (`<type>(<scope>): <title>` + `ticket:<type>`, verified via `verify-issue`) and dispatch a bounded subagent to fix, verify, and merge it.
   - **Extremely complex issues or major architectural improvements**: Do not cram them into the current change; file a compliant proposal issue (`spec(<scope>): <title>` + `spec` + `Backlog`, verified via `verify-issue`) and explicitly highlight it in the final summary.
9. **Subagent Budget Allocation**: Spend subagent slots where context isolation actually pays off:
   - Run lightweight issue authoring (`wayfinder` map drafting, `to-spec` / `to-tickets` splitting) and single-file documentation tickets directly in the main context without spawning dedicated subagents.
   - Bundle closely related research sub-tickets by module into 2–3 parallel research batches (instead of 1 ticket per subagent), reserving ≥50% of the subagent budget for code implementation, independent testing/review, and downstream cascades.

## Autonomous Override Contract (Preserving Manual Sub-Skills)

All atomic skills (`wayfinder`, `six-thinking-hats`, `grill-with-docs`, `research`, `prototype`, `to-spec`, `to-tickets`, `implement-spec`, `code-review`, `template-sync`, `subrepo-sync`, `handoff`, `verify-routing`, `dagu`, `pr`, `tdd`, `wait-what`) remain intact for manual invocation. When `autopilot` dispatches a subagent using any atomic skill:
- Reuse that skill's artifact formats, deterministic scripts (`gh-issue-ops.mjs`, `pengj-templates-cli`), label/status conventions, and verification routing.
- **`autopilot` overrides** all HITL pauses, manual plan confirmations, "stop after charting", and "stop at PR Ready for Review" rules unless a hard circuit breaker fires.

## Progressive Reference Guides (Read On Demand)

- **Evidence, Prototyping/Benchmarking, Side-Issue Triage & Circuit Breakers**: [references/decision-and-evidence.md](references/decision-and-evidence.md)
- **Subagent Role Matrix & Bounded-Context Handoff Relay**: [references/subagent-relay.md](references/subagent-relay.md)
- **Dynamic Cross-Repo Discovery, Topology & Cascading Auto-Merge**: [references/cross-repo-topology.md](references/cross-repo-topology.md)

## Adaptive 3-Tier Execution State Machine

### Phase 0: Mandatory Evidence Intake (All Tiers)
1. Dispatch a fresh **Scout subagent** to inspect the target repository (`AGENTS.md`, `GLOSSARY.md`, relevant ADRs, code paths, and `verify-routing` environment tier) and write concise findings to a temp note.
2. Classify complexity and uncertainty into one of three tiers:

| Tier | Trigger Condition | Execution Path |
| :--- | :--- | :--- |
| **Tier A (Focused Change)** | Single coherent slice, zero architectural ambiguity, verified root cause | Normalize/Create Issue (`verify-issue --expect-status "In progress"`) & Branch → Implementer (`tdd`) → Independent `code-review` (+ Fixer) → Remote Verify (`verify-routing`) → Mandatory Merge to Default Branch & `verify-issue --expect-status Done` → Downstream Cascade |
| **Tier B (Clear Multi-Slice)** | Clear goal requiring multiple slices, refactors, or ≥2 competing technical options | Research (+ Mandatory Prototype/Benchmark on tradeoffs) → `to-spec` → `to-tickets` (`gh-issue-ops.mjs verify-spec`) → Concurrent Implementers & Merger → Independent `code-review` (+ Fixer) → Remote Verify → Mandatory Merge to Default Branch → Downstream Cascade |
| **Tier C (High Fog / Major Architecture)** | Broad pain point, unclear boundaries, or multi-dimensional architectural uncertainty | Auto-`wayfinder` map (`wayfinder:map`) → Autonomous resolution of `research` / `prototype` / architecture decision tickets until fog clears → Seamless handoff into **Tier B** → Mandatory Merge to Default Branch → Downstream Cascade |

### Phase 1: Autonomous Planning & Evidence Resolution
- For **Tier C**: create the `wayfinder:map` issue and drive frontier `research`, `prototype`, and architectural decision tickets autonomously via dedicated subagents until every fog item is resolved or scoped out.
- **Multi-Perspective Advisory Board (`six-thinking-hats`)**: For **Tier B / C** tasks involving foggy requirements, UX/product experience pain points, workflow redesign, or complex cross-role tradeoffs where a single engineering lens risks blind spots, proactively invoke `six-thinking-hats` to run a true de Bono parallel-thinking workshop (automatically streaming each hat round to a dedicated GitHub Issue and closing it with a Blue Hat verdict), then feed those conclusions directly into Spec / ADR / architecture arbitration.
- For **Tier B / C**: whenever ≥2 viable options differ in performance, memory, ergonomics, or edge behavior, dispatch a **Prototyper subagent** to build a throwaway spike/benchmark (routing heavy builds/benchmarks to CI or Dagu per `verify-routing`) and record quantitative results before locking the decision.
- Update `GLOSSARY.md` and create/supersede ADRs whenever domain terms or hard-to-reverse architectural decisions crystallize.
- Publish the spec (`to-spec` conventions, `Backlog`), split into vertical tracer-bullet tickets (`to-tickets` conventions, `gh-issue-ops.mjs` native sub-issue & blocked-by links, `Todo`), and run `verify-spec`.

### Phase 2: Bounded-Context Implementation, Side-Issue Triage & Verification
- Create the integration branch and dispatch fresh-context **Implementer subagents** (isolated worktrees, `tdd`, strict WIP `In progress` status) for ready frontier tickets.
- Merge completed tickets via a **Merger subagent**, opening a Draft PR on the first merge (linking closing references for spec + all tickets) and immediately dispatching newly unblocked frontier tickets.
- Apply **Opportunistic Side-Issue Triage** (see `references/decision-and-evidence.md`) to any non-target issue discovered during implementation or review: fix simple issues directly, spawn a child issue + subagent for complex issues, and log + flag extremely complex or major architectural opportunities for Phase 4.
- Enforce mid-flight **Forced Handoff** (see `references/subagent-relay.md`) whenever any subagent hits retry/expansion/phase-switch thresholds.
- Once all tickets land on the integration branch, transition spec & tickets to `In review`, run an independent **Reviewer subagent** (`code-review` + Architecture Health Gate), and dispatch a fresh **Fixer subagent** to resolve all findings cleanly.
- Verify green status via `verify-routing` (when a high-performance PC Dagu node is configured, run both development verification and final acceptance on Dagu Windows + WSL2 Linux and skip slow cloud CI—triggering cloud CI once right before merge only if GitHub hard branch protection requires `ci/*`; otherwise fall back to native GitHub Actions CI for public repos or same-org `ci-worker` for private repos). Never merge on red checks.

### Phase 3: Mandatory Merge to Default Branch & Federated Downstream Cascade
- **Hard Merge Gate (Primary Repo)**:
  1. Convert the Draft PR to Ready for Review and **execute the merge** into the repository's dynamically detected default branch using its allowed linear strategy (`rebase` / `squash`, falling back to `merge` only if required by repo settings).
  2. **Post-merge verification & merge-close guard (mandatory)**: **Never chain `gh pr merge` with `gh issue close` / `set-status Done` in the same shell command without `set -e` (or an equivalent fail-fast error stop).** Execute the merge first and re-query GitHub API / `gh` to confirm `merged == true` (default branch HEAD updated) **before** closing the primary Issue or calling `set-status Done`—preventing the broken intermediate state where a merge conflict fails while the Issue is prematurely closed. Then confirm the primary Issue is `CLOSED` (close explicitly if needed), set native Status to `Done`, and run `node .agents/skills/setup-matt-pocock-skills/scripts/gh-issue-ops.mjs verify-issue --issue <N> --expect-status Done` (or `verify-spec` for Tier B/C). **Do not proceed to Phase 4 while the primary PR is still open or `verify-issue` fails** unless a hard branch-protection rule physically blocks merging.
- **Federated Downstream Cascade**: If the merged change affects `pengj-templates` or any upstream library/subrepo, execute the **Federated Cascade** (see `references/cross-repo-topology.md`): dynamically discover impacted repos under accessible accounts/orgs, dispatch one bounded subagent per downstream repo in topological order to sync/adapt/review/verify, and **merge + post-verify (`merged == true`)** each green PR into its default branch.

### Phase 4: Final Delivery Summary (`wait-what` Style)
Write the closing summary using the **`wait-what` skill style**: clear context first, concise controlled technical language (ASD-STE100 style), and the repo's `GLOSSARY.md` ubiquitous language. Keep it strictly scannable:
1. **Goal Up Front**: Open with 1–2 plain sentences stating what this task set out to achieve, so after a long conversation the user immediately understands what was done.
2. **Key Points Only (No Implementation Noise)**: State only the high-level outcome, key results (e.g., downstream cascade result), any **extremely complex / major architectural improvements or issues** discovered that warrant follow-up, and any hard circuit-breaker or branch-protection blockers. Omit step-by-step details, file diffs, and debugging logs.
3. **Primary PR & Primary Issue Only**: Explicitly state which **primary PR** was merged into the default branch and which **primary Issue** was closed (with links/numbers). **Do NOT list child/sub-issues or child/sub-PRs.**