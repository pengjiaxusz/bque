# .pengj-templates/just/rust-ci.just — local test partition recipes (managed by the rust-ci layer)
# List all declarative test partitions and their crates
list-partitions:
    @pengj-templates-cli test-part list --dir .

# Run a single declarative test partition (e.g. just test-part core)
[windows]
test-part NAME *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; pengj-templates-cli test-part run --dir . --partition {{NAME}} --profile default --bque -- {{ARGS}}
[unix]
test-part NAME *ARGS:
    @CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" pengj-templates-cli test-part run --dir . --partition {{NAME}} --profile default -- {{ARGS}}

# PR Fast Gate: exact crate/module-level affected tests using [profile.pr] + explicit override for PR-modified tests
[windows]
test-pr *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; pengj-templates-cli test-part affected --dir . --profile pr --bque {{ARGS}}
[unix]
test-pr *ARGS:
    @CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" pengj-templates-cli test-part affected --dir . --profile pr {{ARGS}}

# Run only crates affected by local changes (supports --dry-run / --base <ref> / --partition-level / --with-doc)
[windows]
test-affected *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; pengj-templates-cli test-part affected --dir . --profile pr --bque {{ARGS}}
[unix]
test-affected *ARGS:
    @CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" pengj-templates-cli test-part affected --dir . --profile pr {{ARGS}}

# Run transitive reverse-dependency closure tests via scripts/affected_closure.py (supports --dry-run / --base <ref> / --crates <pkg...> / --profile <name>)
[windows]
test-affected-closure *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; python scripts/affected_closure.py --bque {{ARGS}}
[unix]
test-affected-closure *ARGS:
    @CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" python3 scripts/affected_closure.py {{ARGS}}

# Normalize tracked Git file mtimes (root + initialized submodules) to HEAD commit timestamps to avoid build.rs cache invalidation
[windows]
restore-git-mtime *ARGS:
    @python scripts/restore-git-mtime.py {{ARGS}}
[unix]
restore-git-mtime *ARGS:
    @python3 scripts/restore-git-mtime.py {{ARGS}}

# Run clippy (--no-deps) only on exact crates affected by local changes (supports --dry-run / --base <ref>)
[windows]
clippy-affected *ARGS:
    @$d = if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli worktree target-dir --dir . 2>$null }; $env:CARGO_TARGET_DIR = if ($LASTEXITCODE -eq 0 -and $d) { $d } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }; pengj-templates-cli test-part clippy-affected --dir . --bque {{ARGS}}
[unix]
clippy-affected *ARGS:
    @CARGO_TARGET_DIR="$(command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli worktree target-dir --dir . 2>/dev/null || printf '%s' "${CARGO_TARGET_DIR:-target}")" pengj-templates-cli test-part clippy-affected --dir . {{ARGS}}