---
work_package_id: WP02
title: egui overlay inside the tray app
dependencies:
- WP01
requirement_refs:
- FR-007
- FR-008
- NFR-002
planning_base_branch: feat/highlight-v2
merge_target_branch: feat/highlight-v2
branch_strategy: Planning artifacts for this mission were generated on feat/highlight-v2. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/highlight-v2 unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-highlight-v2-01M96DJ6
base_commit: 0449ce46da07ab005479a9ff61235d0457920ef9
created_at: '2026-12-06T19:44:40.231470+00:00'
subtasks:
- T004
- T005
- T006
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-gui/
create_intent:
- crates/hf-gui/src/overlay.rs
- crates/hf-gui/src/overlay_tests.rs
execution_mode: code_change
owned_files:
- crates/hf-gui/src/overlay.rs
- crates/hf-gui/src/overlay_tests.rs
- crates/hf-gui/src/lib.rs
- crates/hf-gui/src/systray.rs
- crates/hf-gui/Cargo.toml
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 - egui overlay inside the tray app

## Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load `implementer-ivan` (role `implementer`, agent `claude`).

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/highlight-v2`
- **Merge target branch**: `feat/highlight-v2`

## Project rules that apply to every subtask

- Test first (directive 034). No `unwrap` or `expect` outside test code. No new crate beyond `zbus` and `winit` (plan.md). No `OrExpr`. Every new public item documented.
- `cargo fmt`, `cargo clippy -p <crates> --all-targets -- -D warnings` and the tests of the changed crates must pass.
- Commit only your own files, with the repo's attribution lines.
- Shared files (settings dialog, Cargo.toml, docs tables): minimal edits; sibling missions edit `hf-gui/src/dialog.rs`, `hf-driver`, `hf-driver-a11y`.

## Objectives & Success Criteria

Requirements: FR-007, FR-008, NFR-002. See `spec.md` and `plan.md` in the mission folder.

## Subtasks

### T004
Failing tests first for the pure parts in `overlay_tests.rs`: `OverlayItem` validation (empty list, more than 100, non-positive size); `scene_bounds` (union of items inflated by thickness and padding, label room above); label anchor (label above the item, below when there is no room above); `clamp_text` (cut with an ellipsis, control characters replaced); `to_color32`; `viewport_builder` fields (hidden, transparent, no decorations, always on top, passthrough, no taskbar, not resizable, inactive); `session_support` cases kept from v1 (the function stays in `highlight.rs` and is re-used).

### T005
Implement `overlay.rs`: `OverlayItem`, the process-global state (`OnceLock` of a struct with `Mutex<Option<Scene>>` and the `egui::Context`), `start_overlay()` (support check, then a thread running `eframe::run_native` with `event_loop_builder` calling `EventLoopBuilderExtX11::with_any_thread(true)` on Linux), the `eframe::App` (clear colour transparent; reads the scene; sends `OuterPosition`, `InnerSize`, `Visible`; draws fill, border and labels with the resolved style; hides at the deadline; slow keep-alive repaint), `highlight_show(items, style, duration)`, `highlight_hide()`. Before `start_overlay` or after a failed start both return `GuiError` with the reason. Add the `winit` dependency to `hf-gui/Cargo.toml` (Linux only, workspace line from WP01). Export from `lib.rs`. Test the draw plan as a pure function if rendering needs a display.

### T006
`systray.rs`: after `gtk::init` call `start_overlay()` (a failure is a warning, the tray still runs) and add a `Highlight test` menu entry that shows one demo item with title and description using `Settings::load()` (defaults when it fails) and `Highlight::style()`, and hides after the default duration. No tests (needs a tray host): say so in the module docs. Keep `highlight_window` for now; WP03 removes it with its CLI.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
