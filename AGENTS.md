<!-- PENGJ_TEMPLATE_START -->

# bque Coding Standards
- **Build and test**: Run `just check` / `just test`; use `cargo nextest run` for targeted tests (never `cargo test`, except `--doc`). In a Cloud Sandbox / No-Build Environment (`PENGJ_CLOUD_SANDBOX=1` or non-CI VM with `<= 2` CPU cores, total RAM `<= 4 GiB`, or avail `< 3 GiB`), **strictly forbid ALL local builds, tests, AND checks** (including `cargo check`/`clippy`/`test`/`fmt` and `just`) — route all checks and tests remotely via the Warm DevBox Pool (`devbox --run-id <RUN_ID> sync-exec --workdir . "<cmd>"`) or configured remote CI (see `verify-routing` skill).
- **Rust style & lints**: Write idiomatic Rust targeting zero `clippy::all` (`-D warnings`) and `clippy::pedantic` awareness, following the official Rust API Guidelines, Microsoft Pragmatic Rust Guidelines, and Google Rust Style Guide (no glob imports, avoid `unwrap`/`expect` in library code, prefer `#[expect]` over `#[allow]`); project-local conventions (including Chinese programming and rules outside this block) always take precedence.
- **Incremental checks & test layout**: Prefer `just clippy-affected` (or `cargo clippy --no-deps -p <crate>`) and `cargo nextest run -p <crate>` for iterative changes. In crates with `tests/integration/main.rs` or sharded `tests/integration_*/main.rs`, register new integration tests inside an existing shard (`mod foo;`) instead of creating standalone `tests/*.rs` binaries.
- **Silent dependency migration upgrade**: Whenever `.pengj-templates/migrations.toml` exists and any registered upstream has `current_ref != last_migrated_ref`, automatically invoke `dependency-migrate` without waiting for human reminders to consume all pending `docs/migrations/*.md` ledger entries in `(old_ref, new_ref]`, adapt host code, and advance `.pengj-templates/migrations.toml`; conversely, **strictly forbid** fetching remote upstream versions or bumping dependencies autonomously inside unrelated feature or bugfix PRs.
- **Commit before reply**: Stage only your own paths and commit & push them before replying, following each repository's own commit workflow; never ask whether to commit. When the worktree still carries someone else's uncommitted edits, commit your part but do not push and do not touch those files. For multi-repo changes (submodules, downstream template syncs) commit every repository separately, children before the parent pointer (conventional commit: `type(scope): subject`).
- **Code comments**: Comments must be in English.
- **Code-language guard**: English code and strings only (no foreign script); exceptions use `lang-ok` / `lang-allow`, audit with `just gate-check`.
<!-- PENGJ_TEMPLATE_END -->

<!-- Project-specific guidelines can be added below (outside the anchor markers) and will be preserved on template updates -->

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues (`pengjiaxusz/bque`), managed via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context layout: root `GLOSSARY.md` + `docs/adr/` (created lazily when domain terms or ADRs settle). See `docs/agents/domain.md`.
