---
name: reframe
description: >-
  Teach the expert vocabulary for what you are building, borrow terms from neighboring fields that solved the same problem, then rewrite your description with them. Use for /reframe when you lack the right terminology.
disable-model-invocation: true
metadata:
  credits:
    skill: reframe
    author: Lauren Tan (@poteto)
    source: "https://github.com/cursor/plugins/blob/main/pstack/skills/reframe/SKILL.md"
---

# Reframe

Teach the operator the expert words for what they are building. Start from their own files, code, and description, not a generic summary.

If their description could name more than one problem, first list the two or three problems it could be, each with the one term that names it and the concrete sign that tells it apart from the others. Then teach the words for the most likely one and say why you picked it.

1. **Core terms (8 to 12, ranked by impact on what gets built)**: For each term, give:
   - the word and its meaning in one plain sentence,
   - the part of their description or code it names,
   - one real project, paper, or system that uses it that way (verify any link before citing; cut any citation you cannot confirm),
   - what it lets them ask an agent for.
2. **Neighboring fields (2 to 3)** that solved the same shape of problem under other names: for each, state what carries over, where the analogy breaks, and which useful terms come back.
3. **Blind spots**: name what they did not mention but should care about.
4. **Rewritten description**: rewrite their original description using the new words so they can send it straight into `/sharpen`, `/grill-me`, or `/to-spec`.

No padding.