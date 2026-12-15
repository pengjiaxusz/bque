# .pengj-templates/just/rust.just — common tasks for a single-crate Rust project (managed by the rust layer)
# Imported by the root justfile based on the selected layers. If the project has its own
# orchestration, set options["just_recipes"] = "none" and keep these recipes in the project-owned area.

# Build (Windows: global queue + Idle priority)
[windows]
build *ARGS:
    @bque run -- cargo build {{ARGS}}
    @if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli target prune --auto --dir . }
[unix]
build *ARGS:
    cargo build {{ARGS}}
    @command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli target prune --auto --dir . || true

# Check (clippy with all features, warnings are errors)
[windows]
check *ARGS:
    @bque run -- cargo clippy --no-deps --all-targets --all-features -- -D warnings {{ARGS}}
    @if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli target prune --auto --dir . }
[unix]
check *ARGS:
    cargo clippy --no-deps --all-targets --all-features -- -D warnings {{ARGS}}
    @command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli target prune --auto --dir . || true

# Test (cargo-nextest)
[windows]
test *ARGS:
    @bque run -- cargo nextest run --all-features {{ARGS}}
    @if (Get-Command pengj-templates-cli -ErrorAction SilentlyContinue) { pengj-templates-cli target prune --auto --dir . }
[unix]
test *ARGS:
    cargo nextest run --all-features {{ARGS}}
    @command -v pengj-templates-cli >/dev/null 2>&1 && pengj-templates-cli target prune --auto --dir . || true

# Doctests only (cargo-nextest does not run doctests)
[windows]
test-doc *ARGS:
    @bque run -- cargo test --doc --all-features {{ARGS}}
[unix]
test-doc *ARGS:
    cargo test --doc --all-features {{ARGS}}

# Benchmark (suspends background builds for a clean CPU environment)
[windows]
bench *ARGS:
    @bque bench -- cargo bench {{ARGS}}
[unix]
bench *ARGS:
    cargo bench {{ARGS}}


# Format code (lightweight, no queue)
fmt:
    cargo fmt

# Format check (CI only)
fmt-check:
    cargo fmt --check

# Format only Rust files changed since origin/main (uses rustfmt.toml when present)
[windows]
fmt-diff:
    @$files = @(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs' | Where-Object { $_ -and (Test-Path $_) }); if ($files.Count -eq 0) { exit 0 }; if (Test-Path rustfmt.toml) { rustfmt --config-path rustfmt.toml @files } else { rustfmt @files }
[unix]
fmt-diff:
    @files=$(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs'); if [ -z "$files" ]; then exit 0; fi; if [ -f rustfmt.toml ]; then printf '%s\n' "$files" | xargs rustfmt --config-path rustfmt.toml; else printf '%s\n' "$files" | xargs rustfmt; fi

# Check formatting of Rust files changed since origin/main (uses rustfmt.toml when present)
[windows]
fmt-diff-check:
    @$files = @(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs' | Where-Object { $_ -and (Test-Path $_) }); if ($files.Count -eq 0) { exit 0 }; if (Test-Path rustfmt.toml) { rustfmt --check --config-path rustfmt.toml @files } else { rustfmt --check @files }
[unix]
fmt-diff-check:
    @files=$(git diff --name-only --diff-filter=ACMR origin/main..HEAD -- '*.rs'); if [ -z "$files" ]; then exit 0; fi; if [ -f rustfmt.toml ]; then printf '%s\n' "$files" | xargs rustfmt --check --config-path rustfmt.toml; else printf '%s\n' "$files" | xargs rustfmt --check; fi

# Prune stale target/ artifacts (keeps recent compiled deps; supports --dry-run / --keep-days / --max-size)
clean-stale *ARGS:
    pengj-templates-cli target prune --dir . {{ARGS}}

# Full CI check (each sub-command takes the lock separately; bque handles re-entrancy)
ci: fmt-check check test