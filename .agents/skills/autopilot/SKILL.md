---
name: autopilot
description: >-
  Fully autonomous end-to-end engineering orchestrator: give it a pain point or goal and it handles evidence gathering, prototyping/benchmarking, architectural decisions, spec/ticket planning, parallel bounded-context subagent implementation, review, CI verification, auto-merge to default branch, and cascading updates across all accessible related repositories.
disable-model-invocation: true
---

# Autopilot (Fully Autonomous End-to-End Orchestrator)

One explicit invocation takes a raw pain point or goal all the way to green merges on the default branch—and cascades breaking or template changes across every accessible related repository—without stopping for routine human decisions.

## Core Principles

1. **Evidence First (No Research, No Opinion)**: Every claim, bottleneck hypothesis, or design tradeoff must be backed by primary sources (codebase reads, official docs, or executable spikes/benchmarks). Guessing is forbidden.
2. **Long-Term Optimal Architecture (Zero Compromise, Zero Compat Shims)**: Never compromise design quality because of code volume—agents write code cheaply. If adding a feature exposes architectural rot, refactor the root cause cleanly. Outside production database/persistent-data migrations, do **not** add backward-compatibility layers or deprecated wrappers; break cleanly and update all accessible downstream consumers.
3. **Federated Repo Topology**: Treat all accessible repositories under the user's accounts/organizations as one unified system. Upstream does not carry compatibility debt for downstream; once upstream lands green on its default branch, automatically update and adapt all impacted downstream repositories and merge them to their default branches.
4. **Ultra-Thin Orchestrator + Bounded-Context Relay**: The main agent is strictly a lightweight coordinator (state board + pointers only; never reads large source trees, dumps long logs, or writes business code directly). Delegate every phase, slice, review, and downstream repo to fresh-context subagents, and enforce mid-flight `handoff` relays whenever context or retries cross bounds.
5. **Minimal Circuit-Breaker Boundary**: Do not ask the user routine design, scoping, or tradeoff questions. Pause and escalate **only** on hard circuit breakers (irreversible production/persistent-data loss, external billing/credentials/account permissions, or an unrecoverable retry loop).

## Autonomous Override Contract (Preserving Manual Sub-Skills)

All atomic skills (`wayfinder`, `grill-with-docs`, `research`, `prototype`, `to-spec`, `to-tickets`, `implement-spec`, `code-review`, `template-sync`, `subrepo-sync`, `handoff`, `verify-routing`, `pr`, `tdd`) remain intact for manual invocation. When `autopilot` dispatches a subagent using any atomic skill:
- Reuse that skill's artifact formats, deterministic scripts (`gh-issue-ops.mjs`, `pengj-templates-cli`), label/status conventions, and verification routing.
- **`autopilot` overrides** all HITL pauses, manual plan confirmations, "stop after charting", and "stop at PR Ready for Review" rules unless a hard circuit breaker fires.

## Progressive Reference Guides (Read On Demand)

- **Evidence, Prototyping/Benchmarking, Architecture & Circuit Breakers**: [references/decision-and-evidence.md](references/decision-and-evidence.md)
- **Subagent Role Matrix & Bounded-Context Handoff Relay**: [references/subagent-relay.md](references/subagent-relay.md)
- **Dynamic Cross-Repo Discovery, Topology & Cascading Auto-Merge**: [references/cross-repo-topology.md](references/cross-repo-topology.md)

## Adaptive 3-Tier Execution State Machine

### Phase 0: Mandatory Evidence Intake (All Tiers)
1. Dispatch a fresh **Scout subagent** to inspect the target repository (`AGENTS.md`, `GLOSSARY.md`, relevant ADRs, code paths, and `verify-routing` environment tier) and write concise findings to a temp note.
2. Classify complexity and uncertainty into one of three tiers:

| Tier | Trigger Condition | Execution Path |
| :--- | :--- | :--- |
| **Tier A (Focused Change)** | Single coherent slice, zero architectural ambiguity, verified root cause | Issue/Branch → Implementer (`tdd`) → Independent `code-review` (+ Fixer) → Remote Verify (`verify-routing`) → Auto-Merge → Downstream Cascade |
| **Tier B (Clear Multi-Slice)** | Clear goal requiring multiple slices, refactors, or ≥2 competing technical options | Research (+ Mandatory Prototype/Benchmark on tradeoffs) → `to-spec` → `to-tickets` (`gh-issue-ops.mjs verify-spec`) → Concurrent Implementers & Merger → Independent `code-review` (+ Fixer) → Remote Verify → Auto-Merge → Downstream Cascade |
| **Tier C (High Fog / Major Architecture)** | Broad pain point, unclear boundaries, or multi-dimensional architectural uncertainty | Auto-`wayfinder` map (`wayfinder:map`) → Autonomous resolution of `research` / `prototype` / architecture decision tickets until fog clears → Seamless handoff into **Tier B** → Auto-Merge → Downstream Cascade |

### Phase 1: Autonomous Planning & Evidence Resolution
- For **Tier C**: create the `wayfinder:map` issue and drive frontier `research`, `prototype`, and architectural decision tickets autonomously via dedicated subagents until every fog item is resolved or scoped out.
- For **Tier B / C**: whenever ≥2 viable options differ in performance, memory, ergonomics, or edge behavior, dispatch a **Prototyper subagent** to build a throwaway spike/benchmark (routing heavy builds/benchmarks to CI or Dagu per `verify-routing`) and record quantitative results before locking the decision.
- Update `GLOSSARY.md` and create/supersede ADRs whenever domain terms or hard-to-reverse architectural decisions crystallize.
- Publish the spec (`to-spec` conventions, `Backlog`), split into vertical tracer-bullet tickets (`to-tickets` conventions, `gh-issue-ops.mjs` native sub-issue & blocked-by links, `Todo`), and run `verify-spec`.

### Phase 2: Bounded-Context Implementation & Verification
- Create the integration branch and dispatch fresh-context **Implementer subagents** (isolated worktrees, `tdd`, strict WIP `In progress` status) for ready frontier tickets.
- Merge completed tickets via a **Merger subagent**, opening a Draft PR on the first merge (linking closing references for spec + all tickets) and immediately dispatching newly unblocked frontier tickets.
- Enforce mid-flight **Forced Handoff** (see `references/subagent-relay.md`) whenever any subagent hits retry/expansion/phase-switch thresholds.
- Once all tickets land on the integration branch, transition spec & tickets to `In review`, run an independent **Reviewer subagent** (`code-review` + Architecture Health Gate), and dispatch a fresh **Fixer subagent** to resolve all findings cleanly.
- Verify green status via `verify-routing` (native GitHub Actions CI for public repos, same-org `ci-worker` Commit Statuses for private repos, on-demand Dagu for real GPU/Win11/benchmarks). Never merge on red checks.

### Phase 3: Auto-Merge & Federated Downstream Cascade
- Mark PR Ready for Review and **auto-merge** into the repository's default branch using its allowed linear strategy (`rebase` / `squash`), confirming spec and child tickets close cleanly.
- If the merged change affects `pengj-templates` or any upstream library/subrepo, execute the **Federated Cascade** (see `references/cross-repo-topology.md`): dynamically discover impacted repos under accessible accounts/orgs, dispatch one bounded subagent per downstream repo in topological order to sync/adapt/review/verify, and auto-merge each green PR into its default branch.

### Phase 4: Final Delivery Summary
Report concisely to the user:
1. Key architectural decisions made & the evidence/benchmark data behind them (with ADR/Spec links);
2. Primary repository merged PR, closed issues, and CI verification summary;
3. Downstream cascade table (each impacted repository, sync/adaptation PR link, merge status);
4. Any hard circuit-breaker or branch-protection blockers (if encountered).
