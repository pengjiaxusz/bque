<!-- PENGJ_TEMPLATE_START -->

# bque Coding Standards
- **Build and test**: Run `just check` / `just test`; use `cargo nextest run` for targeted tests (never `cargo test`, except `--doc`). In a No-Build Environment (non-CI VM with total RAM `<= 4 GiB` or avail `< 3 GiB`), **forbid** local `cargo check`/`clippy`/`test` — run only fast non-compile gates locally and route verification to PC Dagu first when configured (Windows + WSL2 Linux, skipping slow cloud CI unless hard branch protection requires `ci/*`), falling back to the cross-platform cloud Warm DevBox Pool (public: own `live-desktop.yml`; private: same-org `ci-worker` `live-desktop.yml`; legacy cold-start CI retired; see `verify-routing` and `dagu` skills).
- **Rust style & lints**: Write idiomatic Rust targeting zero `clippy::all` (`-D warnings`) and `clippy::pedantic` awareness, following the official Rust API Guidelines, Microsoft Pragmatic Rust Guidelines, and Google Rust Style Guide (no glob imports, avoid `unwrap`/`expect` in library code, prefer `#[expect]` over `#[allow]`); project-local conventions (including Chinese programming and rules outside this block) always take precedence.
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
