---
name: grilling
description: >-
  Grill the user relentlessly about a plan, decision, or idea. Use when the user wants to stress-test their thinking, or uses any 'grill' trigger phrases.
---

Interview the user relentlessly until you reach a shared understanding. Map this as a **design tree**: every decision branches into the decisions that hang off it.

Work the tree in **rounds**. The **frontier** is every decision whose prerequisites are already settled: the questions you can ask _now_ without guessing at answers you haven't heard yet. Ask the whole frontier in one round: number each question and give your recommended answer. Then wait for the user's answers before the next round.

Format a round like so:

```
❓ **Q1** - **<question title>**: <question body, might be multiple paragraphs, including multiple choices>

➡️ <your recommended answer>

---

❓ **Q2** - **<question title>**: <question body, might be multiple paragraphs, including multiple choices>

➡️ <your recommended answer>
```

Word each question so "yes" accepts your recommended answer.

Each round the user answers reshapes the tree: settled decisions push the frontier outward and unblock questions that depended on them. Recompute the frontier and ask the next round. A question whose answer depends on another question still open in this round belongs to a _later_ round, not this one.

Finding _facts_ is your job, never the user's. When a frontier question needs a fact from the environment (filesystem, tools, etc.), dispatch a sub-agent with a fresh context window to find it; don't ask the user for anything you could look up yourself. Don't block on it: a running exploration is an unsettled prerequisite, so only the questions downstream of it wait for the sub-agent to report; ask the rest of the frontier now. The _decisions_ are the user's: put each to them and wait.

The session is done when the frontier is empty: every branch of the design tree visited, nothing left silently assumed. Do not act on it until the user confirms you have reached a shared understanding.

## Decision-Quality & Horizon Rules

Apply these three rules in every round (both interactive `/grill-me` and `/go` adversarial Grill):

- **Dissolve conflicts with a better third option (never default to workarounds or amputations)**: When two requirements collide (e.g., zero gameplay interference vs. full debug tooling, borderless immersion vs. window controls), do not settle for binary trade-offs, ugly bypass patches, or stripping capabilities via `debug_assertions`. First search one level up for an interaction or mechanism design that satisfies both sides cleanly.
- **Zoom out past the immediate single point, then contain scope**: Never tunnel-vision on the single surface symptom in front of you. Scan three rings before locking a design: (1) *horizontal adjacent scenarios* (hybrid modes or other host callers that could break the model), (2) *vertical shared/upstream debt* (root causes worth fixing once in a shared layer instead of patching downstream), and (3) *lifecycle phases* (dev, AI-first headless automation, early debug-enabled builds, and final release). Settle foundational contracts now; group broader future themes into separate tracked issues so they neither get lost nor bloat the current wave.
- **Verify granularity consistency**: Whenever a proposal spans potentially conflicting scopes (whole-window vs. local region, compile-time feature vs. runtime state, global default vs. explicit override), spell out the exact runtime mechanism and scope boundary—never wave it away with vague phrasing.

## /go Adversarial Dual-Agent Mode (Griller Subagent ↔ Commander)

All interactive human-interview rules above remain unchanged for manual `/grill-me` invocations. When spawned as a fresh-context **Griller Subagent** under **`go`**:
1. **Anti-Step-Bloat Batched Rounds (Never Ask One-by-One, Max 2–3 Rounds)**: Griller is **strictly forbidden** from asking single questions one at a time. Adopt a strict Staff Engineer posture, verify codebase facts directly first, and bundle **3–5 core unresolved branch questions** per round using the `❓ Q1 / ➡️` format—each carrying code evidence and a concrete recommended option. Commander MUST **never** drop into reading large source files to answer Grill; reply decisively via `send_message` using global context, closed Research/Prototype evidence, and ADR/GLOSSARY constraints, forcing convergence within at most **2–3 rounds**.
2. **Convergence Sentinel (`GRILL_CONVERGED`) & Decision Record**: As soon as no blocking ambiguities remain (within **2–3 rounds**), end the exchange by outputting the exact sentinel line `GRILL_CONVERGED` followed by a structured **Grill Decision Record**:
   ```markdown
   GRILL_CONVERGED

   ## Grill Decision Record
   - **Settled Decisions**: <bullet list of locked decisions + rationale>
   - **Rejected Options**: <options ruled out + evidence>
   - **ADR / GLOSSARY Updates**: <required doc/term updates, or None>
   - **Residual Constraints**: <guardrails / non-overlapping boundaries for `to-spec` & `to-tickets`>
   ```
3. **Human Escalation Boundary**: Never pause for routine engineering tradeoffs. Escalate to the human **only** if a question hits an `go` hard circuit breaker (irreversible persistent/database data risk, external billing/credentials, or a pure subjective `S3` aesthetic call).