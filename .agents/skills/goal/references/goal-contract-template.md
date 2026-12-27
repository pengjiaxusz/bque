<!-- PENGJ_TEMPLATE_START -->
# Goal Constitution, Living Fog of War & Epoch Ledger Template

Store every active `/goal` state in a **pinned GitHub Goal Issue** (paired with per-subgoal Milestones and `wayfinder:map` issues) so cross-account `Remote Worker` sandboxes and handed-off L0 sessions share one conflict-free source of truth.

The Goal Issue separates **immutable intent** (Sections 1–2, fixed as the constitution for all Proxy-Humans) from **living spiral state** (Sections 3–6, continuously updated as each epoch lands and exposes new horizons).

## 1. Goal Issue Body Template

```markdown
# [GOAL] <Concise North Star Title>

## 1. North Star Direction (Immutable)
<High-level observable destination distilled from the user's original notes. Describes what the finished system can do—never locks in premature implementation steps or a rigid full-lifecycle roadmap.>

## 2. Taste, Design Principles & Hard Invariants (Proxy-Human Constitution)
- **Core Taste & Architecture Philosophy**: <e.g., data-oriented, zero compatibility shims, explicit over implicit>
- **Never Break**: <public APIs, persisted data migrations, existing green tests, platform targets>
- **Hard Out-of-Bounds**: <product pivots or external credential/account actions forbidden without human approval>

## 3. Active Sub-Goals & Dynamic Fitness (Rolling Horizon)
| Sub-Goal | Milestone / Map | Stage | Fitness Check / Evidence | Judge Mode |
| :--- | :--- | :--- | :--- | :--- |
| Example: Core ECS & Frame Loop | `M1-ecs-loop` (#12) | `executing` | `just ci` + frame stability bench | `script` |
| Example: Asset Pipeline & Hot Reload | `M2-assets` (#19) | `wayfinding` | ADR + Spec + vertical slice demo | `llm_judge` |

## 4. Living Fog of War (Emergent Questions & Future Directions)
<!-- Continuously fed by Horizon Explorer, Wayfinder Lead, and /go execution receipts.
     Items here are NOT pre-committed tickets; they are re-evaluated from latest `main` each epoch. -->
- `[seed]` Physics & collision integration boundary with ECS
- `[emergent from Epoch 2]` GPU resource lifetime leaks under rapid scene reload
- `[emergent from Epoch 3]` Editor gizmo & debug overlay architecture

## 5. Out of Scope (Pruned Tangents)
<!-- Explicitly pruned by Horizon Explorer / Wayfinder Lead to prevent scope explosion,
     with a one-line rationale so future epochs do not rediscover them. -->
- Networking / multiplayer sync: outside single-player engine North Star.

## 6. Swarm Budget & Circuit-Breaker Guardrails
- `max_epochs`: `unlimited` (or integer cap if bounded; long-horizon goals rely on stall/regress circuit breakers rather than a small fixed round cap)
- `max_parallel_tracks`: `auto` (`min(available_bus_slots, file_disjoint_execution_tracks)`, spare slots allocated to Track A exploration)
- `allow_racing`: `gated` (max 2 lightweight spikes only for irreversible or `>= 30%` impact choices)
- `max_stalled_rounds`: `2`
- `merge_policy`: `direct_if_disjoint` (disjoint tracks self-merge to `main`; coupled tracks use 1 dedicated `Consolidator`)
- `overnight_poll`: `disabled` (or `enabled`, zero-token `bus poll` wakeups)
```

## 2. Epoch Ledger Comment Template (Appended Every Step 4)

```markdown
### Epoch N — `<CONVERGED | EPOCH_ADVANCED | PROGRESS | REGRESS | STALLED>`
- **Exploration Track (Track A)**: `<Sub-directions discovered / Wayfinder maps refined / ADRs & Specs landed>`
- **Execution Track (Track B)**: `K` tracks (`track-a` PR #101 MERGED; `track-b` PR #102 MERGED)
- **Fitness & Capability Delta**:
  - `tests`: 100% green (`just ci`)
  - `new_capability`: <concise observable capability now live on `main`>
- **Emergent Signals Fed Back to Living Fog**:
  - <new module, bottleneck, or architectural question surfaced during this epoch>
- **Audit Evidence**: `<CI run URL / benchmark JSON summary / North Star Auditor verdict>`
- **Skill Evolution Signal**: `NONE` (or `dispatched skill-evolver via bus relay` + one-line reason)
- **Next Action**: `<Re-Horizon Epoch N+1 | Continue Track B | bus parent handoff | Circuit-break ready-for-human | Converged>`
```
<!-- PENGJ_TEMPLATE_END -->