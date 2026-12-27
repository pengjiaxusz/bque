# .pengj-templates/just/worktree.just — parallel worktrees sharing one build directory (managed by the worktree layer; template updates overwrite this file)
# The shared directory is the **main worktree's target/**: the CLI resolves the main worktree with git (git-dir vs common-dir, falling back to `git worktree list`), so every worktree of the same repository gets the same value; the build recipes in rust.just / rust-workspace.just read that value via `worktree target-dir`, so there is exactly one derivation.
# Cost: `cargo clean` (or `git clean -xdf`) in the main worktree wipes the intermediate artifacts of every worktree — a full rebuild for all of them.
# Only intermediate artifacts are shared. Final binaries keep a fixed path inside the shared directory, so parallel worktrees overwrite each other — isolate run artifacts per worktree in the project.

# Print the shared build directory (the single source: the CLI derives it, recipes and the health check both read it)
wt-target:
    @pengj-templates-cli worktree target-dir --dir .

# Check the shared build directory: exists, writable, not overridden elsewhere
wt-check:
    @pengj-templates-cli worktree check --dir .

# Fix mode: create the shared directory when it is missing (only fills gaps, never overwrites)
wt-fix:
    @pengj-templates-cli worktree check --dir . --fix

# Usage: just wt-create feature-a — creates the branch and the sibling directory, wires the shared build directory and fills in submodules
wt-create name:
    @pengj-templates-cli worktree create {{name}} --dir .