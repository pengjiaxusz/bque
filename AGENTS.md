<!-- PENGJ_TEMPLATE_START -->

# bque Coding Standards

- **Cloud sandbox preflight**: In a cloud sandbox (non-CI VM without `PENGJ_CLOUD_SANDBOX=1` or `~/.config/pengj-cloud-env.sh`), **forbid** editing code, running checks/builds, or opening PRs before running your skill's remote entrypoint bootstrap script. Immediately after entering this repo, run `repo-skills .` to scan `.agents/skills/`; whenever the user invokes `/<name>` or matches an `[AUTO]` skill, read its full `SKILL.md` before acting.
- **Build and test**: Run `just check` / `just test`; use `cargo nextest run` for targeted tests (never `cargo test`, except `--doc`). In cloud sandboxes or no-build environments, route all builds, checks, and tests remotely per the `verify-routing` skill instead of running them locally.
- **Rust style & lints**: Write idiomatic Rust targeting zero `clippy::all` (`-D warnings`) and `clippy::pedantic` awareness, following the official Rust API Guidelines, Microsoft Pragmatic Rust Guidelines, and Google Rust Style Guide (no glob imports, avoid `unwrap`/`expect` in library code, prefer `#[expect]` over `#[allow]`); project-local conventions (including Chinese programming and rules outside this block) always take precedence.
- **Three-beat verification, warm runners & test layout**: Follow the three-beat cadence — inner loop (5-15s): `cargo nextest run --no-tests=fail --profile fast -p <crate> -E 'test(<module>)'`; pre-merge PR fast gate (30-90s): `just test-affected-closure` (or `just test-pr` / `just test-affected`) + `just clippy-affected` + `just fmt-diff-check` + `just gate-check`; full regression runs asynchronously via 30-min `scheduled-full-sweep.yml` (avoid full-workspace tests on small PRs). On cloud warm runners (`devbox`), acquire 1 runner, iterate with single-roundtrip `devbox sync-exec`, hold the lease across the entire `Verify <-> Fix` loop, and `devbox release` only at handoff/completion. In crates with `tests/integration/main.rs` or sharded `tests/integration_*/main.rs`, register new integration tests inside an existing shard (`mod foo;`) instead of creating standalone `tests/*.rs` binaries.
- **No human polling / autonomous async chaining**: Never ask the user to remind you when CI, remote builds, preheat runs, or subagents finish (e.g., never say "let me know when it finishes"). Wait/poll autonomously with ETag-aware tooling (e.g., `ci-ctl.py`) and chain directly into the next step; if a turn boundary is hit, use continuation/subagent-waiting mechanisms—never classify async waits as `【needs-user】`.
- **Default `go` & autonomous repo inference**: For engineering, debugging, or optimization prompts with no explicit `/<skill>`, default to reading and executing `.agents/skills/go/SKILL.md` (explicit `/<other>` overrides; pure read-only lookups stay lightweight). When the user omits a repository name, infer the target repo from UI screenshots, domain cues, and repo registry metadata before asking.
- **Silent dependency migration upgrade**: Whenever `.pengj-templates/migrations.toml` exists and any registered upstream has `current_ref != last_migrated_ref`, automatically invoke `dependency-migrate` without waiting for human reminders to consume all pending `docs/migrations/*.md` ledger entries in `(old_ref, new_ref]`, adapt host code, and advance `.pengj-templates/migrations.toml`; conversely, **strictly forbid** fetching remote upstream versions or bumping dependencies autonomously inside unrelated feature or bugfix PRs.
- **Commit before reply**: Stage only your own paths and commit & push them before replying, following each repository's own commit workflow; never ask whether to commit. When the worktree still carries someone else's uncommitted edits, commit your part but do not push and do not touch those files. For multi-repo changes (submodules, downstream template syncs) commit every repository separately, children before the parent pointer (conventional commit: `type(scope): subject`).
- **Repository primary language & CI gate**: Configured via `repo_lang` (`zh` | `en`) in `.pengj-templates/manifest.json` and `.pengj-templates/gate.toml`, unifying documentation, commit subjects, and GitHub Actions workflow language (`pengj-templates-cli gate check-ci-lang`).
- **UI copy leak redline**: Never expose internal dev info (ADR/Issue/PR IDs, internal file paths, database/engine names, or engineering jargon) in user-facing UI copy; keep debug details in logs/dev tools (`pengj-templates-cli gate check-ui-copy`).
- **Code comments**: Comments must be in English.
- **Code-language guard**: English code and strings only (no foreign script); exceptions use `lang-ok` / `lang-allow`, audit with `just gate-check`.
<!-- PENGJ_TEMPLATE_END -->

<!-- Project-specific guidelines can be added below (outside the anchor markers) and will be preserved on template updates -->

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues (`pengjiaxusz/bque`), managed via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context layout: root `GLOSSARY.md` + `docs/adr/` (created lazily when domain terms or ADRs settle). See `docs/agents/domain.md`.
