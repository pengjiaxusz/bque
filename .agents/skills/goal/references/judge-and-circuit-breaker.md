<!-- PENGJ_TEMPLATE_START -->
# Tiered Independent Judge & Circuit Breakers

## 1. Tiered Evaluation (Maximize Token ROI)

Never spend LLM tokens judging what a deterministic script can prove:

| Fitness Criterion Type | Judge Mechanism | Cost |
| :--- | :--- | :--- |
| **Mechanical / Quantitative** (tests pass, clippy/lint zero, benchmark p95 <= target, coverage >= target) | Run deterministic verification script/CI on `main`; exit code + JSON output IS the verdict | **0 extra LLM tokens** |
| **Subjective / Experiential / Architectural** (UI visual polish, game feel, UX parity, module deepening quality) | Dispatch fresh-context **`Independent Judge`** (`--weight small`) receiving only Goal Contract + measured artifacts/screenshots + diff summary | Minimal bounded tokens |

## 2. Independent Judge Isolation Rules

When an LLM `Independent Judge` is required:
1. **Strict Fresh Context**: Never reuse a `Track Commander`, `Discovery Scout`, or `Racer` session as Judge.
2. **Evidence-Only Input**: Pass only the Goal Issue fitness table, previous round's baseline numbers, and fresh `main` verification outputs/screenshot URLs. Omit implementation rationalizations and chat history.
3. **Anti-Goodhart Check**: Verify that metrics improved genuinely—reject any round that weakened tests, lowered lint bars, hardcoded benchmark cases, or broke declared Invariants (verdict = `REGRESS`).

## 3. Four-State Verdict Contract

Every Step 3 evaluation must terminate in exactly one verdict:

- **`CONVERGED`**: Every target in the Fitness Function is satisfied with verified evidence and zero invariant violations. Action: close out Goal, post human-readable summary, clean up Watchdog & parent registration.
- **`PROGRESS`**: At least one core fitness metric moved meaningfully closer to target with zero invariant regressions. Action: append Round Ledger, fire async `skill-evolver` if signaled, proceed to Round `N+1`.
- **`REGRESS`**: A core metric worsened or an invariant broke. Action: do **not** run broad discovery; next round dispatches a focused P0 fix/revert track immediately.
- **`STALLED`**: No meaningful metric advancement (e.g., churned code, trivial refactors, repeated dead-ends). Action: increment `stalled_rounds`.

## 4. Circuit Breakers (Prevent Infinite Token Burn)

Halt the autonomous loop immediately, label the Goal Issue `ready-for-human`, and emit a concise blocker report when **any** of the following triggers:
1. **Consecutive Stalls**: `stalled_rounds >= max_stalled_rounds` (default `2`).
2. **Round Budget Exhausted**: `current_round >= max_rounds` (default `10`).
3. **Unrecoverable Regression**: `2` consecutive `REGRESS` verdicts on the same invariant/metric.
4. **Hard External Blocker**: Missing credentials, external API/service outage, or fundamental product-direction decision outside the Goal Contract.
<!-- PENGJ_TEMPLATE_END -->