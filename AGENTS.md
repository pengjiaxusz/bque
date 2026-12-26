<!-- PENGJ_TEMPLATE_START -->

# bque Coding Standards
- **Build & test**: Run `just check` / `just test`; use `cargo nextest run` for targeted tests (prefer over `cargo test`, except `--doc`).
- **Rust style & lints**: Write idiomatic Rust targeting zero `clippy::all` (`-D warnings`) and `clippy::pedantic` awareness, following the official Rust API Guidelines, Microsoft Pragmatic Rust Guidelines, and Google Rust Style Guide (no glob imports, avoid `unwrap`/`expect` in library code, prefer `#[expect]` over `#[allow]`); project-local conventions (including Chinese programming and rules outside this block) always take precedence.
- **Rust test layout**: Prefer targeted tests during iteration (`cargo nextest run --no-tests=fail -p <crate> -E 'test(<module>)'`). In crates with `tests/integration/main.rs` or sharded `tests/integration_*/main.rs`, register new integration tests inside an existing shard (`mod foo;`) instead of creating standalone `tests/*.rs` binaries.
- **Root-cause & Pit-of-Success first (underlying over callsite)**: Whenever fixing any bug, refactoring UI, or resolving silent failures (e.g., no audio, unresponsive buttons, framework-default leaks), always diagnose and fix the underlying framework, engine, or shared module first. Even when the immediate trigger is caller misuse, treat "easy to misuse or silently fail" as an underlying design flaw—harden the underlying type/API contracts, fail-safe invariants, or explicit error surfacing so wrong usage cannot easily recur, rather than merely patching the business callsite.
- **Explicit over implicit (no silent defaults)**: Prefer explicit declarations, required parameters, and unambiguous state transitions across configs, API contracts, and function signatures over implicit defaults, hidden conventions, or silent fallbacks; surface missing required inputs or invalid states immediately via type constraints or fail-fast errors rather than guessing or silently recovering.
- **Commit before reply**: Stage only your own paths and commit & push them before replying (conventional commit: `type(scope): subject`). When the worktree carries someone else's uncommitted edits, commit your part without pushing or touching those files; for multi-repo changes, commit children before the parent pointer.
- **Project skills**: Repository engineering and workflow skills live in `.agents/skills/`; read the matching `SKILL.md` before executing specialized tasks.
- **Repository primary language**: Keep documentation, commit subjects, and GitHub Actions workflows consistently in English.
- **UI copy redline**: Never expose internal dev info (ADR/Issue/PR IDs, internal file paths, database/engine names, or engineering jargon) in user-facing UI copy; keep debug details in logs or dev tools.
- **No code comments**: Do not write explanatory comments in source code (including `//`, `/* */` implementation comments and `///`, `//!` doc comments); rely on clear naming, type constraints, and clean decomposition instead. Only `// SAFETY:` invariants (including same-indent `//` continuation lines), `// ui-copy-ok:`, `// PENGJ_TEMPLATE_START` / `// PENGJ_TEMPLATE_END`, and `// SPDX-License-Identifier:` are permitted.
<!-- PENGJ_TEMPLATE_END -->

<!-- Project-specific guidelines can be added below (outside the anchor markers) and will be preserved on template updates -->

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues (`pengjiaxusz/bque`), managed via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context layout: root `GLOSSARY.md` + `docs/adr/` (created lazily when domain terms or ADRs settle). See `docs/agents/domain.md`.
