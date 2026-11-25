---
work_package_id: WP02
title: Tray backend, wiring and docs
dependencies: [WP01]
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-005
- FR-006
- FR-008
- NFR-001
- NFR-002
- NFR-003
- C-001
planning_base_branch: feat/system-tray
merge_target_branch: feat/system-tray
branch_strategy: Planning artifacts for this mission were generated on feat/system-tray. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/system-tray unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-system-tray-01M89KG5
base_commit: 5c2389c538c47f41027284d0c263b92b0da402aa
created_at: '2026-11-25T15:07:33.426586+00:00'
subtasks:
- T005
- T006
- T007
- T008
phase: Implementation
history:
- at: '2026-11-25T15:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/tray_backend.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/tray_backend.rs
- crates/handsfree/src/egui_gui.rs
- crates/handsfree/src/app.rs
- crates/handsfree/Cargo.toml
- Cargo.toml
- docs/help/README.md
- docs/architecture.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Tray backend, wiring and docs

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Review Feedback

Check the `review_ref` in the Activity Log below or `spec-kitty agent tasks status`. Address every feedback item before declaring this work package done.

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/system-tray`
- **Merge target branch**: `feat/system-tray`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`. Public items are documented.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review, WITHOUT `--cfg hf_tray`. Tests that need a display are `#[ignore]`. The tray gets no GUI tests.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/system-tray-01M89KG5/spec.md`, `plan.md`, `research.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

The tray icon itself, behind `--cfg hf_tray`, wired into the window app, with a safe fallback and docs (FR-001 to FR-006, FR-008, NFR-001 to NFR-003, C-001).

## Subtasks

### T005 – Cargo wiring
`crates/handsfree/Cargo.toml`: `[target.'cfg(hf_tray)'.dependencies] tray-icon = { version = "0.26", default-features = false, features = ["ksni"] }` (add the version to the workspace dependency table only if the workspace convention requires it). Workspace `Cargo.toml` lints: `unexpected_cfgs = { level = "warn", check-cfg = ['cfg(hf_tray)'] }` in the existing lint table. Check: a normal `cargo build -p handsfree` does not compile `tray-icon` (`cargo tree -p handsfree -e normal | grep -c tray-icon` is 0), and `RUSTFLAGS="--cfg hf_tray" cargo build -p handsfree` builds.

### T006 – Backend
`tray_backend.rs`, `#![cfg(hf_tray)]` through `#[cfg(hf_tray)] mod tray_backend;` in `lib.rs`: `start(sender: TraySender, state: RunState, wake: Box<dyn Fn() + Send + Sync>) -> Result<TrayHandle, TrayError>` builds a `tray-icon` menu from `tray_entries(state)` (item id = entry id), a small generated RGBA icon, and a menu-event handler that maps the clicked id with `action_for`, sends it and calls `wake`. `TrayHandle::set_state(RunState)` updates each item's enabled flag from `tray_entries`. `TrayError` (thiserror) carries the cause. No tests (NFR-002).

### T007 – Wiring and fallback
`egui_gui.rs`: in the eframe creation closure create `tray_channel()`; under `#[cfg(hf_tray)]` call `tray_backend::start` with `cc.egui_ctx.request_repaint` as the wake callback; on `Err` log one `tracing::warn!` with the cause and carry on. `app.rs`: `HandsfreeApp::with_tray(receiver, handle)` (the handle is optional); in `ui()` drain the receiver and `apply` each action exactly as a window click would (a `Quit` closes the window), and call `set_state` after a frame in which the run state changed. The parts of this that do not need a tray (drain and apply order, state push condition) get headless unit tests with a fake `TrayHandle`-like trait object.

### T008 – Docs and manual check
`docs/help/README.md`: what the tray shows, how to build with it (`RUSTFLAGS="--cfg hf_tray" cargo build -p handsfree`), GNOME needs an AppIndicator/StatusNotifier extension, what happens without one. `docs/architecture.md`: the two layers and the cfg. Add a short manual check list to the Activity Log (icon appears; Record/Pause/Stop/Quit work; Pause greyed while idle; no host: warning logged and the window works). Run `make quality-gate` without the cfg, and `RUSTFLAGS="--cfg hf_tray" cargo clippy -p handsfree -- -D warnings` with it.

## Definition of Done

- With `--cfg hf_tray` the icon and menu work on a desktop with a tray host; without the cfg nothing of the tray backend is compiled.
- Failure to start the tray logs one warning and the window still works.
- `make quality-gate` passes without the cfg; clippy passes with the cfg; docs updated.

## Risks and reviewer guidance

- Reviewer: `tray-icon` must not appear in `cargo tree` of a normal build; the backend has no unwrap/expect; a tray failure never stops handsfree.
- A tray click while the window is idle must still be applied (repaint wake).

## Activity Log

- 2026-11-25T15:30:00Z – system – Prompt generated via /spec-kitty.tasks
