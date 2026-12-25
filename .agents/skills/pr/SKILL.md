---
name: pr
description: >-
  Use when writing a PR body.
metadata:
  credits:
    skill: show-me
    author: Dex Horthy
    organisation: Humanlayer
    url: "https://github.com/humanlayer/skills/blob/main/plugins/show-me/skills/show-me/SKILL.md"
---

Use this template for writing the PR body:

```markdown
## Summary

<diagram, diff-sketch, or tree>

## Evidence

- **Before:** <screenshot/output/failing test run>
  **After:** <screenshot/output/passing test run>

## Merge Danger

**Door:** <one-way or two-way>

<optional: description>

**Blast Radius:** <one-word description>

<optional: potential ramifications of merge>
```

## Sections

Skip all preambles and keep prose brief. Use the user's domain language from `GLOSSARY.md`.

### Summary

Pick the smallest view that makes the key point clear.

- Show logic or an algorithm as pseudocode:

```text
on(save)
  if content is unchanged
    return cached result
  write new content
  return fresh result
```

- Show runtime control flow as a call tree:

```text
submitForm
  createSession
    persistPrompt
    launchAgent
  navigateToSession
```

- Show UI structure as a component tree, including state and module boundaries that matter:

```text
<SessionPage> (apps/example/src/routes/session.tsx)
  useSessionEvents()
  <SessionToolbar>
    <RunSkillButton> (packages/ui)
```

- Show file responsibility or a broad refactor as a shallow file tree:

```text
src/
├── commands/       # parses user actions
├── sessions/       # owns session state
└── transport/      # sends API requests
```

- Show component interaction, control flow, or data flow with Mermaid:

```mermaid
sequenceDiagram
    participant User
    participant UI
    participant Daemon
    User->>UI: choose command
    UI->>Daemon: send expanded prompt
    Daemon-->>UI: stream result
```

- Use `diff` when the point is what changes and the surrounding shape already exists. Match the diff shape to the topic.

For a component change:

```diff
 <SessionPage>
   useSessionEvents()
   <SessionToolbar>
+    <RunSkillButton />
   <SessionTimeline>
+    <SkillResultCard />
```

For a file-layout change:

```diff
 src/
 ├── commands/
+│   └── show-me.ts       # expands the slash command
 ├── sessions/
-└── transport.ts
+└── transport/
+    ├── client.ts
+    └── stream.ts
```

For a call-tree or call-stack change:

```diff
 submitForm
   createSession
     persistPrompt
+    expandSkillMention
     launchAgent
-  navigateToSession
+  navigateToSession
+    subscribeToEvents
```

For a state or control-flow change:

```diff
 on(save)
-  write content
+  if content is unchanged
+    return cached result
+  write new content
+  invalidate cache
```

- Show the whole block when most of it is new, when omitted context would hide ownership or order, or when the user needs a copyable target shape:

```ts
function expandSkill(command: string): string {
  const skillName = command.slice(1);
  return `use the ${skillName} skill`;
}
```

#### Guidance

Place each visual next to the short text it supports. Keep only the calls, files, props, states, and boundaries needed to answer the user's current question or the options to resolve the current discussion point.

You may use one of these, you may use several, it is unlikely you will use all of them. Use your judgement and don't overwhelm the user.

### Evidence

Concrete evidence that the change works. Show a before and after.

- **UI / Layout / Rendering / Interaction PRs (Mandatory when matching `.github/visual-manifest.toml` `ui_paths`)**:
  - Deliver **1–3 curated bandwidth-friendly native `user-attachments` visuals** via `gh >= v2.107.0 --attach` to pass `gate.yml`—**WebP (`q=82–85`, target `< 300 KB`, hard cap `1 MiB`)** for static Before/After comparisons, or **high-compression H.264 MP4 (`libx264`, `yuv420p`, `CRF 28`, `15–20fps`, `-movflags +faststart`, `-an` when silent, `<= 20s`, target `< 1.5 MiB`, hard cap `4 MiB`, bare URL on its own line, never `#alt`, never inside Markdown tables; no WebM/GIF)**; never use draft release `untagged-*` links.
  - For hitbox, focus, drag, or avoidance changes, include **1 dual-frame diagnostic overlay** (clean final frame + semi-transparent click/drag trajectory or hitbox overlay, default WebP; PNG allowed only as an explicit exception when lossless pixel-level comparison is required).
  - Capture on **Cloud Desktop Live DevBox (software-rasterized real OS desktop)** with pre-capture sanitization (clear screen / target window only, zero tokens/secrets) and pass the 6-point Capture-as-QA visual gate before attaching; reserve **Physical GPU Machine (L4)** notes strictly for GPU-hardware-dependent items.
  - **Four-skill scope boundary**: `pr` only delivers 1–3 curated PR-level visuals to pass the visual evidence gate and **does not** maintain persistent main-branch galleries (delegate persistent visual board updates to `visual-boards`, L1–L4 sweeps/capture/defect triage to `qa-accept`, and end-to-end orchestration/parent-spec closure to `go`).
  - Pure non-visual refactors touching `ui_paths` must state `[skip-visual: <reason>]` explicitly; repeat iterations update the single visual comment in place (`--edit-last`) instead of stacking comments.
- **Migration Ledger & Watermark Gate (Mandatory when `[migration]` or `.pengj-templates/migrations.toml` applies)**:
  - **Upstream repos**: whenever the PR changes public APIs, adds a new subsystem, or touches `[migration].watch_paths` in `.pengj-templates/gate.toml`, include a sharded `docs/migrations/YYYY-MM-DD-<slug>.md` entry and reference it in the PR body—or, if there is strictly zero downstream migration impact (internal refactor, tests, or packaging-only change), include an explicit `[skip-migration: <concrete reason>]` in the PR body (never leave the reason blank).
  - **Downstream repos**: whenever the PR bumps a dependency tracked in `.pengj-templates/migrations.toml`, confirm that `dependency-migrate` was executed and `last_migrated_ref` was advanced, summarizing any `applied_ids` or intentionally `dismissed_ids`.
- **Execution-based evidence** is A-tier for non-visual changes: test results, console output. Show the exact test that now fails and passes, using pseudocode.

### Merge Danger

Describe whether it's a one-way or two-way door. You can walk back through two-way doors, but not one-way doors. A PR that is cheap to roll back is lower risk. Changes that involve destructive actions or hard-to-reverse decisions are one-way doors.

The blast radius is the potential impact or scope of the changes introduced by this PR. Consider all possibilities. Examples are layout shift, breakages for consumers, mobile responsiveness, etc.