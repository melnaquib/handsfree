---
work_package_id: WP01
title: Overlay window and pure logic in hf-gui
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-007
- NFR-001
- NFR-002
planning_base_branch: feat/highlight-overlay
merge_target_branch: feat/highlight-overlay
branch_strategy: Planning artifacts for this mission were generated on feat/highlight-overlay. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/highlight-overlay unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-highlight-overlay-01M96A92
base_commit: f3d032ea3f2139584e4eb3720c619fdcccb07d67
created_at: '2026-12-06T18:39:30.956893+00:00'
subtasks:
- T001
- T002
- T003
phase: Implementation
history:
- at: '2026-12-06T18:50:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/hf-gui/
create_intent:
- crates/hf-gui/src/highlight.rs
- crates/hf-gui/src/highlight_tests.rs
execution_mode: code_change
model: ''
owned_files:
- crates/hf-gui/src/highlight.rs
- crates/hf-gui/src/highlight_tests.rs
- crates/hf-gui/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 - Overlay window and pure logic

## Do This First: Load Agent Profile

Load the agent profile `implementer-ivan` (role `implementer`) and follow its guidance.

## Review Feedback

Check `review_ref` in the Activity Log or `spec-kitty agent tasks status`. Address every item first.

## Project rules

- Spec first, then types, then a failing test, then code. No `unwrap`/`expect` outside tests. `thiserror` for errors; every public item documented.
- No new crate or dependency. Do not edit shared files beyond `crates/hf-gui/src/lib.rs` (one `mod` and one `pub use` line).
- Gate: `cargo fmt`, `cargo clippy -p hf-gui --all-targets -- -D warnings`, `cargo test -p hf-gui`. Tests over 40 lines go in `highlight_tests.rs`.
- Read first: `spec.md`, `plan.md`, `research.md`, `docs/tech-stack/gui.md`.

## Subtasks

### T001 - Verdict and validation (tests first)
`session_support(linux, env)` and `check(x, y, w, h, duration)` as in plan.md. Tests: Windows/macOS ok with an empty env; Wayland via `XDG_SESSION_TYPE`; Wayland via `WAYLAND_DISPLAY` even with `DISPLAY` set; X11 ok; Linux with neither display errors with "no display"; NaN, infinite, zero and negative sizes, zero and NaN duration are refused; negative position allowed.

### T002 - Viewport builder (tests first)
`viewport_builder(x, y, w, h)` returns `egui::ViewportBuilder`; test the public fields: position, inner_size, decorations false, transparent true, window_level AlwaysOnTop, mouse_passthrough true, taskbar false, resizable false, active false.

### T003 - Window and exports
`HighlightApp` (transparent `clear_color`, border stroke, close after the deadline), `highlight_window(x, y, w, h, duration)` (support check, input check, `eframe::run_native`), `highlight_supported()`. Export both from `lib.rs`. Test the stroke rectangle helper (inset by half the stroke).

## Definition of Done

- All three subtasks done with unit tests; gate commands above pass; no new dependency; no display needed by any test.

## Reviewer guidance

- Wayland and no-display must return an error before any window exists. No input is read from the overlay.

## Activity Log

- 2026-12-06T18:50:00Z - system - Prompt generated via /spec-kitty.tasks
