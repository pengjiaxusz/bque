<!-- Pull request checklist. Delete the sections that do not apply. -->

## What changed

## Evidence

<!-- When changes match `.github/visual-manifest.toml` `ui_paths`, attach 1-3 curated data-saving visuals (WebP screenshot, target < 300 KB, <= 1 MiB, PNG only when lossless pixel comparison is explicitly required; or high-compression H.264 MP4, <= 20s, <= 4 MiB) via `gh >= v2.107.0 --attach` (or state `[skip-visual: <reason>]` for pure non-visual refactors). -->

## Checklist

- [ ] Every commit subject follows `type(scope): subject`.
- [ ] Every commit subject is written in English; no Han characters in it.
- [ ] The `gate` check is green (including visual evidence when `ui_paths` are touched).


> The check runs on the server, so it needs nothing from your machine. To catch the same problems before pushing, enable the local gate once: `just doctor --fix` (or `pengj-templates-cli gate hooks install`).
