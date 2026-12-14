# .pengj-templates/just/release.just — unified cloud release entry point (managed by the just layer; template updates overwrite this file)
# Track: public repository -> dispatches release.yml on the current repository.

# Trigger cloud release (optional VERSION and REF)
release VERSION="" REF="": (_release-dispatch VERSION REF "false" "false")

# Trigger cloud draft release for manual review (optional VERSION and REF)
release-draft VERSION="" REF="": (_release-dispatch VERSION REF "true" "false")

# Trigger cloud dry-run release (build, package & verify without creating tag or Release)
release-dry VERSION="" REF="": (_release-dispatch VERSION REF "false" "true")


[private]
[windows]
_release-dispatch VERSION REF DRAFT DRY_RUN:
    @$ErrorActionPreference = 'Stop'; \
    if (-not (Get-Command gh -ErrorAction SilentlyContinue)) { Write-Error "GitHub CLI (gh) is required to trigger cloud release."; exit 1 }; \
    $ver = '{{VERSION}}'; \
    $ref = '{{REF}}'; \
    $draft = '{{DRAFT}}'; \
    $dryRun = '{{DRY_RUN}}'; \
    if ([string]::IsNullOrWhiteSpace($ver)) { $ver = 'auto' }; \
    $tag = if ($ver -ieq 'auto') { 'auto' } elseif ($ver.StartsWith('v')) { $ver } else { "v$ver" }; \
    $refLabel = if ([string]::IsNullOrWhiteSpace($ref)) { '<default>' } else { $ref }; \
    Write-Host "Dispatching release.yml on current repository (tag_name=$tag, target_ref=$refLabel, draft=$draft, dry_run=$dryRun)..."; \
    $ghArgs = @('workflow', 'run', 'release.yml', '-f', "tag_name=$tag"); \
    if (-not [string]::IsNullOrWhiteSpace($ref)) { $ghArgs += @('-f', "target_ref=$ref") }; \
    if ($draft -eq 'true') { $ghArgs += @('-f', 'draft=true') }; \
    if ($dryRun -eq 'true') { $ghArgs += @('-f', 'dry_run=true') }; \
    & gh @ghArgs; \
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

[private]
[unix]
_release-dispatch VERSION REF DRAFT DRY_RUN:
    @set -e; \
    command -v gh >/dev/null 2>&1 || { printf '%s\n' "Error: GitHub CLI (gh) is required to trigger cloud release." >&2; exit 1; }; \
    VER='{{VERSION}}'; \
    REF='{{REF}}'; \
    DRAFT='{{DRAFT}}'; \
    DRY_RUN='{{DRY_RUN}}'; \
    [ -n "$VER" ] || VER="auto"; \
    case "$VER" in auto|AUTO) TAG="auto" ;; v*) TAG="$VER" ;; *) TAG="v$VER" ;; esac; \
    printf '%s\n' "Dispatching release.yml on current repository (tag_name=${TAG}, target_ref=${REF:-<default>}, draft=${DRAFT}, dry_run=${DRY_RUN})..."; \
    set -- workflow run release.yml -f "tag_name=$TAG"; \
    if [ -n "$REF" ]; then set -- "$@" -f "target_ref=$REF"; fi; \
    if [ "$DRAFT" = "true" ]; then set -- "$@" -f "draft=true"; fi; \
    if [ "$DRY_RUN" = "true" ]; then set -- "$@" -f "dry_run=true"; fi; \
    gh "$@"
