---
name: unslop
description: >-
  Cut AI tells, filler phrases, and formulaic patterns from any prose while preserving meaning and intended tone. Use for /unslop on docs, READMEs, PR descriptions, or articles.
disable-model-invocation: true
metadata:
  credits:
    skill: unslop
    author: Lauren Tan (@poteto)
    source: "https://github.com/cursor/plugins/blob/main/pstack/skills/unslop/SKILL.md"
---

# Unslop

Edit text to remove AI patterns. Scan for the tells below, then rewrite. Preserve meaning and match the intended tone.

## Patterns to cut

- **Trailing participial fluff**: cut "-ing" tails that add no fact ("highlighting...", "ensuring...").
- **Vague attributions**: name the source or delete ("experts believe", "industry standard").
- **Inflated AI vocabulary**: replace words like *delve, crucial, pivotal, showcase, testament, underscore, vibrant, foster, landscape, utilize, leverage* with plain words (*use, key, show*).
- **Hollow linking verbs**: say "is" or "has", not "serves as", "stands as", "boasts", "features".
- **Formulaic rhetoric**: cut "not just X, but Y", forced lists of three, and fake "from X to Y" ranges.
- **Abstract metaphor nouns**: replace *substrate, wedge, vector, nexus, primitive, paradigm, ratchet, flywheel, north star* with the concrete thing.
- **Punctuation and formatting tells**: avoid decorative emojis, overusing em dashes, bolding every noun, or redundant bold-colon labels that restate the sentence.
- **Filler and chatbot phrasing**: cut "in order to", "it is important to note that", praise openers, and generic wrap-up conclusions.
- **Vague feelings instead of facts**: say what it does with a mechanism or number; cut any sentence that could appear unchanged in another project's docs.
- **Passive clutter**: prefer active voice, one clear idea per sentence, and concrete verbs over adverbs.