---
name: worktree
description: >-

  Parallel development with git worktrees sharing the main worktree's `target/`. Covers creating a worktree in one command (branch + sibling directory + submodules), how the shared directory is derived and injected as `CARGO_TARGET_DIR`, how to verify it actually took effect, the artifact-overwrite red line, and the `cargo clean` blast radius. Use when running parallel worktrees, when builds feel slower than expected in a worktree, when disk usage explodes with duplicate target directories, or when a shared target directory silently degraded into an independent one.
  Triggers: worktree, git worktree, parallel development, shared target, CARGO_TARGET_DIR, shared build directory, duplicate target, disk usage, wt-create, wt-check, wt-target.

---

<!-- PENGJ_TEMPLATE_START -->

# worktree — parallel worktrees sharing one build directory

This project uses git worktrees for parallel development, and every worktree builds into **the main worktree's `target/`**. Dependencies compile once instead of once per worktree, and artifacts stay inside the project's own directory tree — nothing piles up in a system-wide shared folder.

## Creating a worktree

```sh
just wt-create feature-a
```

That one command creates the branch, the sibling directory (`<main-repo>-feature-a`, same parent as the main repo), wires the shared build directory, and fills in submodules through the repository init entry point. It refuses to run when the directory or the branch already exists — it never reuses or overwrites an existing worktree.

When manually creating a worktree via `git worktree add` in a repository with submodules, check whether the main worktree's submodule is shallow (`git -C <main-repo-submodule-path> rev-parse --is-shallow-repository` or a `shallow` file in its git dir). For non-shallow submodules, pass `--reference` pointing to the main repository's local `.git/modules/<name>` object store (or `<main-repo-submodule-path>`) to avoid re-cloning submodules over the network; when the main submodule is shallow, skip `--reference` and initialize with `--depth 1`:

```sh
# Non-shallow submodule: reuse the main repo's local .git/modules/ object store (zero network re-clone)
git submodule update --init --reference <main-repo>/.git/modules/<name> -- <submodule-path>

# Shallow submodule (or default lightweight init): skip --reference
git submodule update --init --depth 1
```

## Removing a worktree

`git worktree remove` can fail when a linked worktree contains initialized submodules. Always use the submodule-safe removal template:

```sh
git worktree remove --force <path> || (rm -rf <path> && git worktree prune)
```

## How the shared directory works

The path is **the main worktree's `target/`**. Detection compares `git rev-parse --git-dir` with `--git-common-dir`: when they are equal you *are* the main worktree (plain repo, submodule, `--separate-git-dir` all land here) and `--show-toplevel` gives the root; only a linked worktree reads the first entry of `git worktree list --porcelain`. Every worktree of the same repository therefore derives the same value — a feature branch computes the main worktree's path, not its own. The `just` build recipes inject it as `CARGO_TARGET_DIR`, and the health check reads the same value — there is exactly one derivation.

Do not substitute `worktree list`'s first entry for the whole rule: inside a submodule that command reports the **gitdir** (`.git/modules/<name>`) as the main worktree, which would write artifacts into the repository's git directory.

Because the main worktree's `target/` *is* the shared directory, a plain `cargo build` there needs no injection at all; only linked worktrees are redirected.

```sh
just wt-target    # print the shared directory
just wt-check     # verify: exists, writable, not overridden elsewhere
just wt-fix       # create it when missing (only fills gaps, never overwrites)
```

Do **not** set `target-dir` in `.cargo/config.toml`: that file is merged structurally by the template, and a duplicate table header with your own settings makes the whole file skip writing. Do not hand-build NTFS junctions or symlinks either — an unverifiable link is exactly what silently degrades.

## Red line: final artifacts are overwritten

Intermediate artifacts are safe to share (Cargo's fingerprinting keeps them consistent). **Final binaries keep a fixed path inside the shared directory, so two worktrees building at the same time overwrite each other's output — and so does the main worktree's own build.**

Isolation is the project's decision, not the template's: copy the artifact out of the shared directory, or configure your own output directory. Never assume `target/release/<binary>` belongs to the worktree you are sitting in.

## Cost: `cargo clean` hits every worktree

The shared directory lives inside the main worktree, so `cargo clean` (or `git clean -xdf`) run there deletes the intermediate artifacts of **all** worktrees — every one of them pays a full rebuild. Treat cleaning as a repository-wide action. If you only need to rebuild your own crate, `touch` a source file instead.

## When a build feels slow

A shared directory that silently degraded to an independent one looks exactly like "the build got a little slower". Run `just wt-check` first — it reports missing, unwritable and overridden states instead of leaving you guessing. `just doctor --fix` also creates the directory when it is missing.

<!-- PENGJ_TEMPLATE_END -->


<!-- Project-specific notes go below (outside the block; preserved on update). -->
## Project-specific worktree notes

> Record here: which worktrees exist and what each is for, how your project isolates run artifacts, and any per-worktree configuration that is not derived automatically.
