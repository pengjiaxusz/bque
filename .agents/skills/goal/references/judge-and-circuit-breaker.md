<!-- PENGJ_TEMPLATE_START -->
# Dual-Gate Independent Judge, North Star Audit & Circuit Breakers

## 1. Dual-Gate Evaluation (Local Fitness + Macro North Star Completeness)

In a rolling-horizon spiral, passing the current sub-goal's tests does **not** mean the overarching North Star is done. Verification operates at two tiers so tokens are spent only where judgment is genuinely needed:

| Audit Layer | Mechanism | When Triggered | Token Cost |
| :--- | :--- | :--- | :--- |
| **Gate 1a — Mechanical Fitness** (tests green, zero lints, benchmark `<=` target) | Deterministic script / CI exit code on latest `main` | Every execution wave | **0 extra LLM tokens** |
| **Gate 1b — Subjective / UX Quality** (visual polish, interaction feel, architecture deepening) | Fresh-context **`Independent Judge`** (`--weight small`) fed only Goal Contract + metrics/screenshots + concise diff summary | Only when sub-goal includes subjective/UX criteria | Minimal bounded tokens |
| **Gate 2 — North Star Completeness Audit** (are critical modules or core fog items still missing relative to the unchanging North Star?) | Fresh-context **`North Star Auditor`** (`--weight small`) comparing North Star Outcome against real landed capabilities on `main` + `Living Fog of War` | Whenever an active sub-goal frontier clears (and before declaring `CONVERGED`) | Minimal bounded tokens |

## 2. Independent Auditor Isolation Rules

Whenever an LLM `Independent Judge` or `North Star Auditor` is invoked:
1. **Strict Fresh Context**: Never reuse any `Goal Bootstrapper`, `Horizon Explorer`, `Wayfinder Lead`, `Track Commander`, or `Racer` session as a judge or auditor.
2. **First-Hand Evidence Only**: Provide only the Goal Issue constitution, prior baseline/capabilities, latest `main` measured outputs/screenshots, and concise diff summaries—strip out execution justifications and chat transcripts.
3. **Anti-Goodhart Check**: Any attempt to pass metrics by deleting tests, weakening lints, hardcoding special cases, or violating hard invariants immediately yields `REGRESS`.

## 3. Five-State Verdict Contract

Every Step 4 audit must emit exactly one of these 5 verdicts:

- **`CONVERGED` (True North Star Completion)**: Gate 1 passes **and** Gate 2 (`North Star Auditor`) confirms the overarching North Star is observably fulfilled with no critical missing modules or unaddressed core fog -> post human-readable final summary, prune watches, `bus parent unregister`, exit.
- **`EPOCH_ADVANCED` (Spiral Upward)**: Current sub-goal/wave landed cleanly on `main` (Gate 1 passes), **but** Gate 2 identifies remaining North Star gaps or newly emerged `Living Fog of War` -> append Epoch Ledger, trigger async `skill-evolver` if signaled, and loop back to **Step 1 (`Re-Horizon`)** from the new codebase height.
- **`PROGRESS` (Mid-Epoch Advancement)**: At least one active sub-goal metric/ticket advanced cleanly with remaining frontier work -> append ledger, continue **Step 3** (and pipeline **Step 2** on spare slots).
- **`REGRESS` (Metric or Invariant Regression)**: Core metric degraded or hard invariant broken -> skip breadth discovery; dispatch a single P0 fix/revert track next wave.
- **`STALLED` (Spinning Without Progress)**: No substantive capability or metric gain (e.g., churning refactors or repeated dead-ends) -> `stalled_rounds += 1`.

## 4. Hard Circuit Breakers (Prevent Runaway Token Burn)

Long-horizon spirals do not rely on a small fixed total-round cap, but **must halt immediately**, label the Goal Issue `ready-for-human`, and hand back a crisp blocker report when any of these trip:
1. **Consecutive Stalls**: `stalled_rounds >= max_stalled_rounds` (default `2`).
2. **Consecutive Regressions**: Same invariant or core metric rated `REGRESS` for `2` consecutive waves.
3. **Optional Epoch Cap Reached**: `max_epochs` is explicitly set to a finite integer and reached.
4. **Hard External Blocker**: Missing credentials/permissions, unavailable external service, or a fundamental product-direction pivot outside the Goal Constitution's authority.
<!-- PENGJ_TEMPLATE_END -->