---
name: how
description: >-
  Explore the codebase to answer "how does X work?", trace runtime flow, and answer placement, ownership, or layering questions ("where should this live?"). Use /why for design rationale.
disable-model-invocation: true
metadata:
  credits:
    skill: how
    author: Lauren Tan (@poteto)
    source: "https://github.com/cursor/plugins/blob/main/pstack/skills/how/SKILL.md"
---

# How

Explore the codebase (read-only) to answer "how does X work?" or "where should new code live?" questions.

If the scope is ambiguous, state your interpretation upfront and explore so the user can redirect if needed.

## Approach

1. Trace the real execution path through files, types, and entry points rather than guessing from filenames. When a read-only subagent is available, delegate exploration so the main context stays clean.
2. Explain the subsystem architecture and runtime flow at the level of a senior engineer onboarding onto this area:
   - entry points and data/control flow,
   - module boundaries, invariants, and ownership,
   - exact `file:line` pointers for every key claim.
3. For placement questions ("where should this live?"), compare the candidate modules against existing ownership boundaries and give a clear recommendation.