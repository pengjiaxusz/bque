---
name: dependency-migrate
description: >-
  Domain-agnostic cross-repository dependency migration engine. Automatically consumes sharded upstream migration ledgers (docs/migrations/*.md) across submodule, cargo-git, and release-pin dependencies, executes breaking/new-system/deprecation adaptations, advances .pengj-templates/migrations.toml watermarks, and enforces upstream migration entry authoring standards.
---

# Dependency Migration Engine (`dependency-migrate`)

Consume structured upstream migration ledgers deterministically whenever a dependency pointer moves, and author compliant migration entries in upstream repositories so downstream consumers never have to reverse-engineer git history or compiler errors.

## Silent Trigger Protocol (Downstream)

1. **Zero-Reminder Consumption**: Whenever `.pengj-templates/migrations.toml` exists and any registered upstream has `current_ref != last_migrated_ref` (at session start, during `implement-spec`, or after `subrepo-sync` / dependency bump), run this workflow automatically without waiting for human reminders.
2. **Anti-Pollution Guardrail**: Never pull or bump remote upstream versions autonomously inside unrelated feature or bugfix branches. Consume migrations only when a dependency pointer actually changed or when the user explicitly requests an upstream upgrade.
3. **Supported Upstream Kinds**:
   - `submodule`: local git submodule (`path` + `git diff --name-status --diff-filter=AM <old>..<new> -- docs/migrations/`).
   - `cargo-git`: `Cargo.toml` git dependency (`manifest_path` + GitHub Compare API).
   - `release-pin`: packaged binary or workflow release version pin (`path` + `pattern` regex + GitHub Compare API).

## Downstream Workflow: Consume Migrations & Advance Watermark

### Step 1: Inspect Watermarks & Extract Pending Entries

Run the bundled zero-dependency script to inspect all registered upstreams and extract every added or modified `docs/migrations/*.md` in `(old_ref, new_ref]`:

```bash
# Check all registered upstreams in .pengj-templates/migrations.toml
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs pending

# Structured JSON output for automation
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs pending --json

# Inspect raw diff for a specific upstream or explicit ref range
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs diff \
  --upstream <name> --from <old_ref> --to <new_ref>
```

Already-applied (`applied_ids`) and explicitly dismissed (`dismissed_ids`) IDs are filtered out idempotently.

### Step 2: Execute Adaptation by Entry `kind`

Read each pending migration entry in chronological filename order (`YYYY-MM-DD-<slug>.md`) and act strictly according to its YAML frontmatter `kind`:

| `kind` | Required Action | Watermark Recording |
| :--- | :--- | :--- |
| **`breaking`** | Mandatory code adaptation across all affected crates/call sites until every item in `verification` passes. | Record ID under `--apply`. |
| **`new-system`** | Evaluate whether the new upstream subsystem replaces legacy code or unlocks required capabilities in this repository. Adopt and integrate it when applicable; if intentionally deferred or not applicable, document why in the PR summary. | Record ID under `--apply` (adopted) or `--dismiss` (intentionally skipped). |
| **`deprecation`** | Migrate call sites away from deprecated APIs immediately when low-risk; if deferred, open or link a tracking issue before dismissing. | Record ID under `--apply` (migrated) or `--dismiss` (tracked follow-up). |

**`applied_ids` vs `dismissed_ids` Red Line (Strictly Mutually Exclusive)**:
- If this repository does **not** use the affected module, requires **zero** business code changes, and is evaluated as not needing adoption, **always record it under `dismissed_ids` (`--dismiss`)**—never put it into `applied_ids` out of habit.
- The same migration ID **must never** appear in both `applied_ids` and `dismissed_ids`. `mark-applied` automatically removes newly applied IDs from `dismissed_ids` and newly dismissed IDs from `applied_ids`, and `pending` / `gate check-migration` / `migration check` fail loudly on any overlap.

### Step 3: Verify Before Advancing Watermark

Run the verification steps listed in each entry's `verification` frontmatter field. In no-build cloud sandboxes, delegate compilation and test suites to remote CI / `ci-worker` per `verify-routing`—never run `cargo`/`rustc`/`just` locally in a no-build environment.

### Step 4: Atomically Advance `.pengj-templates/migrations.toml`

After adaptation and verification succeed, advance the watermark atomically (preserving the `# PENGJ_TEMPLATE_START/END` managed header and all other `[[upstream]]` entries):

```bash
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs mark-applied \
  --upstream <name> \
  --ref <new_ref> \
  --apply <id1,id2> \
  --dismiss <optional_id3>
```

Re-run `migration-ledger.mjs pending --fail-on-pending` to confirm zero remaining drift before pushing.

## Upstream Workflow: Authoring Compliant Migration Entries

When modifying public APIs, core subsystems, or files matching `[migration].watch_paths` in `.pengj-templates/gate.toml`:

1. **One File Per Change**: Create `docs/migrations/YYYY-MM-DD-<slug>.md` (lowercase kebab-case) so parallel PRs never collide on a single monolithic `MIGRATION.md`.
2. **YAML Frontmatter Contract**:

```markdown
---
id: 2026-12-16-example-api-change
kind: breaking # breaking | new-system | deprecation
crates:
  - example-core
adrs:
  - ADR-0001
summary: One-sentence summary of what changed for downstream consumers.
verification:
  - cargo check --workspace
  - Verify downstream call sites compile without legacy flags.
---

## Summary
Describe the user-visible or API-level change concisely.

## Migration Steps
Show concrete before/after code snippets and required configuration updates.

## Verification
List exact commands or behavioral checks downstream maintainers should run.
```

3. **Lint Before Commit**:

```bash
node .agents/skills/dependency-migrate/scripts/migration-ledger.mjs lint --dir docs/migrations
```

4. **Explicit Exemption (`[skip-migration: ...]`)**: If a change touches `watch_paths` purely for internal refactoring, formatting, tests, or packaging/release-pin updates (such as breaking a source-vs-binary dependency cycle) with zero downstream migration impact, include `[skip-migration: <concrete reason>]` in the PR body or commit message. Never leave the reason blank.