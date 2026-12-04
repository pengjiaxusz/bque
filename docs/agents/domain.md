# Domain Docs

How engineering skills consume domain documentation when exploring this repository.

## Read Before Exploring

- Repository root **`GLOSSARY.md`** (single-context layout), and
- **`docs/adr/`**: read any ADRs touching the area you plan to change.

If neither exists yet, continue silently without flagging their absence. Domain modeling skills create them lazily once terminology or architectural decisions settle.

## Layout

Single-context repository:

```text
/
├── GLOSSARY.md
├── docs/adr/
│   └── 0001-example-decision.md
└── src/
```

## Conventions

- Use terms defined in `GLOSSARY.md` consistently in issue titles, code proposals, and tests; avoid drifting into discouraged synonyms.
- Explicitly call out any conflict with an existing ADR instead of silently overriding it.
