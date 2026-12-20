---
name: why
description: >-
  Answer "why does X work this way?" or "why did we pick Y?" from git history, commits, PR discussions, and ADRs. Cites the record, marks inferences explicitly, and states gaps. Use /how for runtime behavior.
disable-model-invocation: true
metadata:
  credits:
    skill: why
    author: Lauren Tan (@poteto)
    source: "https://github.com/cursor/plugins/blob/main/pstack/skills/why/SKILL.md"
---

# Why

Answer from the historical record, not just by staring at current code:

1. Read the commits (`git log -S` / `git log -L` / `git blame`), PR discussions, issues, and ADRs (`docs/adr/`) that introduced the target and each later change.
2. Cite what the authors actually wrote (commit SHAs, PR/issue numbers, ADR paths).
3. Explicitly label your own inferences as **inference** rather than established fact.
4. State clearly what the record does **not** answer instead of inventing a backstory.