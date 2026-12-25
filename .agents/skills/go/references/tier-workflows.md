# Tier Workflows & Visual Delivery Details (Go Reference)

## 1. Tier C: Wayfinder Non-Stop Relay Protocol

When entering **Tier C** (high fog / major architectural uncertainty), `go` overrides all **4 manual stop points** in `wayfinder` ("Plan, don't do", "Stop after charting", "Never resolve more than one ticket per session", and `grilling`/`prototype` HITL pauses):

1. Dispatch a fresh-context **Planner subagent** (passing `wayfinder/SKILL.md` path + context pointers; Planner self-reads the skill and runs a Reverse Check-in with Commander before publishing) to chart the `wayfinder:map` issue (attaching a phase Milestone such as `M0: Architecture` via `gh-issue-ops.mjs ensure-milestone` for multi-phase initiatives) and initial child tickets, then immediately **continue without stopping** in a continuous frontier loop (`gh-issue-ops.mjs frontier --map <map>` or `--milestone "<title>"`) until every fog item in `Not yet specified` graduates and all child tickets close:
   - **`wayfinder:research`** → Concurrent **Researcher subagents** (bundled into 2–3 module batches) writing cited findings to throwaway `research/<name>` notes/branches.
   - **`wayfinder:prototype`** → **Prototyper subagent** building a throwaway spike/benchmark (routing heavy builds/benchmarks to Dagu or remote CI per `verify-routing`) and recording quantitative evidence.
   - **`wayfinder:grilling`** → **Adversarial Dual-Agent Grill (`Griller Subagent ↔ Commander`)** (never self-interview in one context).
   - **`wayfinder:task`** → **AFK Task subagent** executing the unblocking prerequisite and recording resulting facts (escalate only on hard circuit breakers).
2. After each resolved ticket, post the resolution comment, close the ticket, append the one-line pointer to `Decisions so far`, graduate newly specifiable fog, and immediately dispatch the next frontier wave.
3. Once fog is zero and all tickets are closed, close the phase Milestone (`gh-issue-ops.mjs close-milestone`) and seamlessly dispatch a fresh **Planner** into `to-spec` + `to-tickets` (assigning implementation wave Milestones such as `M1: Wave 1` when multi-wave) → `implement-spec` concurrent implementation and mandatory merge.

## 2. Tier Q: Sharded QA Sweep, Single Draft Spec & Post-Merge Finalization

When entering **Tier Q** (`/go /qa-accept` or `/qa-accept --auto`):

1. Follow `qa-accept`'s 5-stage orchestration skeleton and Physical GPU Machine zero-damage safety redlines (isolated worktree, shared `CARGO_TARGET_DIR` + `bque`, no `sccache` on Windows shared target, Physical GPU Machine vs Cloud Desktop Live DevBox Lavapipe auto-routing).
2. Partition verification into **3–5 QA batches** dispatched to bounded **QA Shard Subagents** so the main context stays ultra-thin: **dispatch conflict-free batches (static/logic/headless or independent cloud workers) concurrently in parallel**, and serialize ONLY batches contending on the same shared physical GPU or local Dagu runner.
3. **Single Draft Spec Accumulation (Zero Scattered Bare Issues, Delegated to `Integrator / Ops` or `Planner`)**: On the first confirmed defect, delegate `Integrator / Ops` (or `Planner`) to open exactly **1** `Backlog` draft `spec` Issue (`gh-issue-ops.mjs create-issue --draft`, `spec(<scope>): ...`) and append every subsequent batch's defect evidence in place (validated with `verify-issue --draft`)—never run `gh` directly in Commander.
4. After all batches complete, run **Adversarial Dual-Agent Grill** against the accumulated draft `spec` to lock root-cause grouping, non-overlapping file boundaries, and acceptance gates, then dispatch a fresh **Planner** (isolated from `Griller`'s slot) to finalize `to-spec` + `to-tickets` via single-batch Reverse Check-in and pass `verify-spec` (without `--draft`).
5. **Post-Merge Final QA Verification & Watermark Advancement**: After all fix PRs merge to the default branch, run a final verification pass (reusing a completed QA/Verifier slot via `send_message` to conserve subagent slots), clean up temporary worktrees/DAGs, and advance the QA watermark only on 100% green verification.

## 3. Visual Delivery Gate, Media Compression & Parent `spec` Visual Closure

1. **PR Visual Delivery Evidence (`ui_paths`)**: Whenever a PR's diff matches `.github/visual-manifest.toml` `ui_paths`, include native GitHub `user-attachments` media (or an explicit `[skip-visual: <reason>]` for pure non-visual refactors) directly in the initial PR body and verify `gate.yml`'s visual evidence check is green before merging:
   - **Upload tool**: `gh >= v2.107.0 --attach` (native `user-attachments` URL).
   - **Still images**: Bandwidth-friendly WebP (`q=82–85`, target `< 300 KB`, hard cap `1 MiB`); PR diagnostic PNG is allowed only when lossless pixel-level comparison is explicitly required.
   - **Video clips**: High-compression H.264 MP4 (`libx264` + `yuv420p` + `CRF 28` + `15–20fps` + `+faststart`, `<= 20s`, target `< 1.5 MiB`, hard cap `4 MiB`), bare URL on its own line.
2. **Mandatory Parent `spec` Visual Closure Brief & `visual-boards` Gallery Delegation (UI Specs)**: Whenever UI/visual changes merge to the default branch or a UI parent `spec` closes, post one 4-section **Visual Closure Brief** comment on the parent `spec`:
   - **(1) Core Effect Demo**: 1 sentence + end-to-end MP4 or WebP meeting the compression parameters above.
   - **(2) Observation Blind Spots / Pending Physical GPU Machine (L4) Checklist**: explicitly write "None" if there is no physical-GPU dependency.
   - **(3) Known Residual S2/S3 Polish**.
   - **(4) Next-Step Planning Candidates** (2–3 items).
   - When the repo enables `visual-delivery` / `visual-boards`, **delegate persistent gallery updates to `visual-boards`** (in-place full-expanded pure-display updates via `sync-visual-board.mjs --qa-checked`, zero engineering metadata noise). Never hand-edit overview issues with `<details>` collapsible panels.