---
name: repo-create
description: >-

  Guided workflow for creating and bootstrapping a brand-new GitHub repository with pengj-templates. Automatically walks through owner/org, repo name, visibility, tech stack layers (defaulting to Rust nightly + edition 2024 + cargo-nextest), language conventions, full CI, GitHub Issues + auto-delete head branches on merge, Matt Pocock engineering skills setup, and a clean initial entrypoint, then executes the bundled creation script.
  Triggers: repo-create, create repo, new repo, new project, bootstrap repo, init repo, scaffold repo, create github repository.

---

<!-- PENGJ_TEMPLATE_START -->

# Repository Creation & Bootstrap Guide (`repo-create`)

Guide the user through creating a clean, CI-ready GitHub repository powered by `pengj-templates`, recommending sensible defaults so the user can accept with minimal friction or override any axis.

## 1. Guided Configuration Checklist (with Recommended Defaults)

Before creating the repository, confirm any unspecified items (skip items the user already stated explicitly):

| Dimension | Recommended Default | Common Alternatives |
| :--- | :--- | :--- |
| **Owner / Org** | Ask or infer from context (personal account vs organization) | Organization (e.g. `unbound-ui`, `DuntingProject`, `ChahuProject`) or personal |
| **Repository Name** | `kebab-case` lowercase slug | Any valid GitHub repo name |
| **Visibility** | `public` for open-source libraries/tools; `private` for closed apps | `public` / `private` (auto-adds `ci-worker` layer, registers in `<owner>/ci-worker` `TARGET_REPOS`, removes all local `.github/workflows/*.yml` while keeping `test-partitions.toml` & `ci-worker.toml`) |
| **Tech Stack & Layers** | Pure Rust single-crate: `common,just,gate,ci,agent,rust,rust-ci,vscode` | Multi-crate: swap `rust` -> `rust-workspace`; private repo: add `ci-worker` |
| **Rust Toolchain & Tests** | `nightly` + `edition = "2024"` + `cargo-nextest` (mandatory) | `stable` or pinned version if explicitly required |
| **Language Conventions** | English code + Chinese comments + Chinese commits (`--skill-lang zh --commit-zh`) | Chinese programming (`--chinese`); Full English (`--skill-lang en --no-commit-zh`) |
| **GitHub Repo Settings** | `has_issues = true`, `delete_branch_on_merge = true` | Customize per team policy |
| **Matt Pocock Setup** | Enabled by default: GitHub Issues tracker + managed issue/triage labels (`spec`, `ticket:*`, `wayfinder:*`, `bug`, `needs-triage`, `needs-info`, `ready-for-human`) + `GLOSSARY.md` + `docs/adr/` + `## Agent skills` in `AGENTS.md` | Local Markdown tracker or skip |
| **Initial Code State** | Clean blank state printing `hello pengj-templates` with 1 passing unit test | Custom starter template |

## 2. One-Command Bootstrap Script

Use the bundled cross-platform Python 3 script (`.agents/skills/repo-create/scripts/create-repo.py`). It uses only the Python standard library and works with either `gh` CLI or `GH_TOKEN` / `~/.config/gh_token`:

```bash
python3 .agents/skills/repo-create/scripts/create-repo.py \
  --owner <org-or-user> \
  --name <repo-name> \
  --visibility public \
  --layers common,just,gate,ci,agent,rust,rust-ci,vscode \
  --edition 2024 \
  --channel nightly \
  --skill-lang zh \
  --matt-setup \
  --delete-branch-on-merge \
  --blank-hello \
  --push
```

Key flags:
- `--workspace`: Use `rust-workspace` instead of single-crate `rust` when `--layers` is omitted.
- `--chinese`: Enable Chinese programming (`non_ascii_idents` / `non_ascii_literal` allowlists + `mode = "chinese"` in `gate.toml`).
- `--no-commit-zh`: Require English commit subjects instead of Chinese.
- `--output <parent-dir>`: Local parent directory where `<repo-name>` will be scaffolded (default: current directory).
- `--templates-dir <dir>`: Explicit path to `pengj-templates/templates` when running from source.
- `--cli <path>`: Explicit path to `pengj-templates-cli` binary.
- `--no-ci-worker` / `--ci-worker-repo <owner/repo>` / `--keep-local-workflows` (alias `--keep-local-gate`): Control automatic `ci-worker` onboarding for private repos (by default `--visibility private` appends `ci-worker`, registers `<owner>/<name>` in `<owner>/ci-worker` variable `TARGET_REPOS`, and removes all local `.github/workflows/*.yml` to avoid private Actions minute burn).
- `--register-ci-worker-only`: For existing private repositories (e.g. after running `pengj-templates-cli apply`), skip repo creation/scaffolding and directly register `<owner>/<name>` in `<owner>/ci-worker` variable `TARGET_REPOS`.
- `--dry-run`: Preview every step and planned command without creating remote or local files.

## 3. Post-Creation Verification

1. Confirm local checks pass: `cargo fmt --check`, `pengj-templates-cli gate check`, `pengj-templates-cli check-lang --dir .`, and `cargo nextest run` (when local compilation is permitted).
2. Confirm `gate` passes on `main`, and verify `cache-warmer.yml`, `scheduled-full-sweep.yml`, and `live-desktop.yml` (auto-wired to `cache-base`) are intact (`ci.yml` is `workflow_dispatch`-only by default; trigger manually only when full fallback verification is needed).
3. Confirm repository settings: Issues enabled, `delete_branch_on_merge = true`, and triage labels present; for multi-crate workspaces (>= 4-5 crates), split `[[partition]]` in `.pengj-templates/test-partitions.toml` and enable `cargo-hakari` (`.config/hakari.toml`).

<!-- PENGJ_TEMPLATE_END -->