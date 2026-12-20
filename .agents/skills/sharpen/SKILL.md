---
name: sharpen
description: >-
  Make a task deeper, not bigger, then rewrite the prompt with sharper rigor, primary sources, methods, and external verification. Returns only the rewritten prompt without executing it. Use for /sharpen.
disable-model-invocation: true
metadata:
  credits:
    skill: sharpen
    author: Lauren Tan (@poteto)
    source: "https://github.com/cursor/plugins/blob/main/pstack/skills/sharpen/SKILL.md"
---

# Sharpen

Produce a deeper version of the user's task, not a bigger one. Do **not** execute the task itself; return the sharpened prompt for the user to review and send.

Before rewriting the prompt, answer four things briefly:

1. **Expert gap**: what a top professional in this field would do here that the user is not asking for yet.
2. **Rawest material**: the primary, undigested sources they would start from instead of summaries.
3. **Methods and tools**: the specific techniques, measurements, or tools they would apply.
4. **Outside check**: what, other than you or the user, proves the result is right (a test, benchmark, schema, real run, or external oracle).

Then rewrite the user's prompt to ask for exactly that. Have the rewritten prompt instruct the agent to prototype any choice an experiment can settle and recommend an option from observed evidence, leaving product or preference calls that no experiment can settle for the user to decide.