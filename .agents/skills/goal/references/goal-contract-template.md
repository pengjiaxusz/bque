<!-- PENGJ_TEMPLATE_START -->
# Goal Contract & Round Ledger Template

Store every active `/goal` contract in a **pinned GitHub Issue** (paired with a dedicated **GitHub Milestone**) so cross-account `Remote Worker` sandboxes and handed-off L0 sessions share one conflict-free source of truth.

## 1. Goal Issue Body Template

```markdown
# [GOAL] <Short North-Star Title>

## 1. North-Star Outcome
<Describe the observable end-state, not step-by-step implementation details.>

## 2. Objective Fitness Function
| Metric | Baseline | Target | Verification Command / Evidence | Judge Mode |
| :--- | :--- | :--- | :--- | :--- |
| Example: Unit & integration tests | 12 failing | 0 failing | `just ci` (exit code 0) | `script` |
| Example: Frame time p95 | 24.5 ms | <= 16.0 ms | `just bench-frame --json` | `script` |
| Example: UI visual & usability QA | 3 S1 defects | 0 S0/S1 | `/qa-accept` screenshots + Judge | `llm_judge` |

## 3. Invariants & Out-of-Scope
- **Must NOT break**: <Public APIs, persisted data compatibility, existing green tests, etc.>
- **Out-of-scope**: <Areas the loop must NOT touch without human approval>

## 4. Budget & Concurrency Guardrails
- `milestone`: `<M-goal-slug>`
- `max_rounds`: `10`
- `max_parallel_tracks`: `auto` (bounded by `min(available_bus_slots, file_disjoint_frontier_tracks)`)
- `allow_racing`: `false` (or `gated` — max 2 lightweight spikes only when irreversible or >= 30% impact)
- `max_stalled_rounds`: `2`
- `merge_policy`: `direct_if_disjoint` (coupled cross-track PRs route to 1 dedicated `Consolidator`)
- `overnight_poll`: `disabled` (or `enabled` via `bus poll`)

## 5. Escalation Triggers (Pause & Label `ready-for-human`)
- Two consecutive `STALLED` rounds or unrecoverable `REGRESS`.
- Fundamental product positioning or external-account/credential decision required.
```

## 2. Round Ledger Comment Template

Append one compact comment to the Goal Issue at the end of every round (Step 3):

```markdown
### Round N — `<CONVERGED | PROGRESS | REGRESS | STALLED>`
- **Tracks Dispatched**: `K` (`track-a` PR #101 MERGED; `track-b` PR #102 MERGED)
- **Fitness Delta**:
  - `tests`: 12 failing -> 0 failing
  - `frame_time_p95`: 24.5 ms -> 18.2 ms
- **Judge Evidence**: `<CI run URL / benchmark JSON summary / visual-evidence link>`
- **Evolution Signal**: `NONE` (or `DISPATCHED via bus relay -> skill-evolver` with 1-line reason)
- **Next Action**: `<Start Round N+1 | Hand off L0 via bus parent handoff | Halt & label ready-for-human | Done>`
```
<!-- PENGJ_TEMPLATE_END -->