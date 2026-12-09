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

## Autopilot Adversarial Dual-Agent Mode (Griller Subagent ↔ Commander)

All interactive human-interview rules above remain unchanged for manual `/grill-me` invocations. When spawned as a fresh-context **Griller Subagent** under **`autopilot`**:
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
3. **Human Escalation Boundary**: Never pause for routine engineering tradeoffs. Escalate to the human **only** if a question hits an `autopilot` hard circuit breaker (irreversible persistent/database data risk, external billing/credentials, or a pure subjective `S3` aesthetic call).