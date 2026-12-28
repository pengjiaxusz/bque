---
name: repo-create
description: >-

  Guided workflow for creating and bootstrapping a brand-new GitHub repository with pengj-templates. Defaults to one-shot assembly via Project Archetype Preset (`rust-cli` / `rust-lib-workspace` / `rust-desktop-app`) x visibility (`public` / `private`) while preserving explicit extra-layer overlays and full layer overrides, plus Rust nightly + edition 2024 + cargo-nextest, unified `repo_lang`, GitHub Issues + auto-delete head branches on merge, Matt Pocock engineering skills setup, and a clean comment-free initial entrypoint.
  Triggers: repo-create, create repo, new repo, new project, bootstrap repo, init repo, scaffold repo, create github repository.

---

<!-- PENGJ_TEMPLATE_START -->

# Repository Creation & Bootstrap Guide (`repo-create`)

Guide the user through creating a clean, CI-ready GitHub repository powered by `pengj-templates`. Prioritize one-shot full-stack assembly via **Project Archetype Preset × Visibility** so every new Rust repository lands with build/memory/test baselines, shared worktree target, global build queueing, and dual-track release infrastructure on day one—while keeping explicit overlay or override entry points available.

## 1. Guided Configuration Checklist (with Recommended Defaults)

Before creating the repository, confirm any unspecified items (skip items the user already stated explicitly):

| Dimension | Recommended Default | Common Alternatives |
| :--- | :--- | :--- |
| **Owner / Org** | Ask or infer from context (personal account vs organization) | Personal account or target organization (e.g. `my-org`) |
| **Repository Name** | `kebab-case` lowercase slug (e.g. `my-app`) | Any valid GitHub repo name |
| **Project Archetype** | Pick one of the 3 Rust presets (`rust-cli` by default when omitted):<br>- `rust-cli`: single-crate Rust CLI tool<br>- `rust-lib-workspace`: multi-crate Rust library workspace<br>- `rust-desktop-app`: heavyweight Rust desktop application | Omit `--archetype` and pass `--layers <l1,l2,...>` for non-Rust or fully custom layer sets |
| **Visibility Track** | `public` for open-source tools/libraries/apps; `private` for closed repositories | `public` (wires `rust-ci` + `release` + `auto-release`) / `private` (wires `ci-worker` + `auto-release`, registers `<owner>/<name>` in `<owner>/ci-worker` `TARGET_REPOS`, removes local `.github/workflows/*.yml` while preserving `test-partitions.toml` & `ci-worker.toml`) |
| **Extra Overlay Layers** | None (UI framework layers such as `unbound-ui` stay opt-in) | `--extra-layers unbound-ui,subrepo` (or `--layers` alongside `--archetype`) to overlay extra atomic layers without losing the preset |
| **Rust Toolchain & Tests** | `nightly` + `edition = "2024"` + `cargo-nextest` (mandatory default) | `stable` or pinned version only when explicitly required |
| **Primary Language (`repo_lang`)** | `--repo-lang zh` (Chinese docs, commit subjects & CI workflow gate) | `--repo-lang en` (all-English, zero Han characters); add `--chinese` for Chinese identifiers |
| **GitHub Repo Settings** | `has_issues = true`, `delete_branch_on_merge = true` | Customize per team policy |
| **Matt Pocock Setup** | Enabled by default: GitHub Issues tracker + managed labels (`spec`, `ticket:*`, `wayfinder:*`, `bug`, `needs-triage`, `needs-info`, `ready-for-human`) + `GLOSSARY.md` + `docs/adr/` + `## Agent skills` in `AGENTS.md` | Local Markdown tracker or `--no-matt-setup` |
| **Initial Code State** | Clean comment-free blank state printing `hello pengj-templates` with 1 passing unit test | `--no-blank-hello` to keep default template entrypoint |

### Archetype Preset × Visibility Layer Matrix

All three Rust archetypes automatically include the 6 base layers (`common, just, gate, ci, agent, vscode`) plus `worktree` and `bque` as standard defaults, and record the chosen archetype in `.pengj-templates/manifest.json` for downstream `doctor` drift auditing:

| Archetype | `public` Track Layers | `private` Track Layers | Default Options |
| :--- | :--- | :--- | :--- |
| `rust-cli` | base + `worktree, bque, rust, rust-ci, release, auto-release` | base + `worktree, bque, rust, ci-worker, auto-release` | `desktop_app=false`, public: `release_mode="cli"` |
| `rust-lib-workspace` | base + `worktree, bque, rust-workspace, rust-ci, release, auto-release` | base + `worktree, bque, rust-workspace, ci-worker, auto-release` | `desktop_app=false`, public: `release_mode="library"` |
| `rust-desktop-app` | base + `worktree, bque, rust-workspace, visual-delivery, delta-release, rust-ci, release, auto-release` | base + `worktree, bque, rust-workspace, visual-delivery, delta-release, ci-worker, auto-release` | `desktop_app=true`, public: `release_mode="desktop"` |

## 2. One-Command Bootstrap Script

Use the bundled cross-platform Python 3 script (`.agents/skills/repo-create/scripts/create-repo.py`). It uses only the Python standard library and works with either `gh` CLI or `GH_TOKEN` / `~/.config/gh_token`:

```bash
# Recommended: Archetype preset x visibility (one-shot full assembly)
python3 .agents/skills/repo-create/scripts/create-repo.py \
  --owner <org-or-user> \
  --name <repo-name> \
  --archetype rust-cli \
  --visibility public \
  --edition 2024 \
  --channel nightly-2026-12-15 \
  --repo-lang zh \
  --matt-setup \
  --delete-branch-on-merge \
  --blank-hello \
  --push
```

Common flexible overrides:

```bash
# Desktop app preset + opt-in extra layers (e.g. unbound-ui, subrepo)
python3 .agents/skills/repo-create/scripts/create-repo.py \
  --owner <org-or-user> \
  --name <repo-name> \
  --archetype rust-desktop-app \
  --visibility public \
  --extra-layers unbound-ui,subrepo \
  --push

# Explicit layer override (omit --archetype for non-Rust or custom layer sets)
python3 .agents/skills/repo-create/scripts/create-repo.py \
  --owner <org-or-user> \
  --name <repo-name> \
  --visibility public \
  --layers common,just,gate,ci,agent,vscode \
  --no-blank-hello \
  --push
```

Key flags:
- `--archetype <rust-cli|rust-lib-workspace|rust-desktop-app>`: Select the Rust project archetype preset (defaults to `rust-cli` when both `--archetype` and `--layers` are omitted; legacy `--workspace` maps to `rust-lib-workspace`).
- `--extra-layers <l1,l2>`: Overlay extra atomic layers on top of `--archetype` (for example `unbound-ui,subrepo`). Passing `--layers` together with `--archetype` also acts as extra overlay layers.
- `--layers <l1,l2,...>`: Without `--archetype`, explicitly overrides the full layer list (useful for non-Rust or bespoke repositories).
- `--repo-lang <zh|en>` (legacy alias `--skill-lang`): Unified repository primary language for docs, commit subjects, and CI workflow language gate.
- `--chinese`: Enable Chinese programming (`non_ascii_idents` / `non_ascii_literal` allowlists).
- `--output <parent-dir>`: Local parent directory where `<repo-name>` will be scaffolded (default: current directory).
- `--templates-dir <dir>` / `--cli <path>`: Explicit paths to `pengj-templates/templates` and `pengj-templates-cli` when running from source.
- `--no-ci-worker` / `--ci-worker-repo <owner/repo>` / `--keep-local-workflows` (alias `--keep-local-gate`): Control automatic `ci-worker` onboarding for private repos.
- `--register-ci-worker-only`: For existing private repositories, skip repo creation/scaffolding and directly register `<owner>/<name>` in `<owner>/ci-worker` variable `TARGET_REPOS`.
- `--dry-run`: Preview the resolved archetype/layers plan and `pengj-templates-cli` command without creating remote or local files.

## 3. Post-Creation Verification

1. Run local checks: `just doctor --fix` (or `pengj-templates-cli doctor --dir . --fix`), `cargo fmt --check`, `pengj-templates-cli gate check`, `pengj-templates-cli gate check-ci-lang`, `pengj-templates-cli check-lang --dir .`, and `cargo nextest run` (when local compilation is permitted).
2. Confirm remote checks: verify `gate` passes on `main`, and on public Rust repositories confirm `release.yml`, `cache-warmer.yml`, `scheduled-full-sweep.yml`, and `live-desktop.yml` are intact (`ci.yml` is `workflow_dispatch`-only by default).
3. Confirm repository settings & workspace tooling: verify GitHub Issues and `delete_branch_on_merge = true` are enabled and managed labels exist; for `rust-lib-workspace` / `rust-desktop-app`, configure `.config/hakari.toml` (`just hakari`) and split `[[partition]]` in `.pengj-templates/test-partitions.toml` as crate count grows.

<!-- PENGJ_TEMPLATE_END -->