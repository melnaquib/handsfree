---
work_package_id: WP03
title: handsfree entry point and zbus client
dependencies:
- WP01
- WP02
requirement_refs:
- FR-004
- FR-005
- FR-008
- FR-009
- FR-010
- FR-012
- NFR-003
- NFR-004
planning_base_branch: feat/highlight-v2
merge_target_branch: feat/highlight-v2
branch_strategy: Planning artifacts for this mission were generated on feat/highlight-v2. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/highlight-v2 unless the human explicitly redirects the landing branch.
subtasks:
- T007
- T008
- T009
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/tests/highlight_dbus.rs
execution_mode: code_change
owned_files:
- crates/handsfree/src/highlight.rs
- crates/handsfree/src/highlight_tests.rs
- crates/handsfree/tests/highlight_dbus.rs
- crates/handsfree/Cargo.toml
- crates/hf-gui/src/highlight.rs
- crates/hf-gui/src/highlight_tests.rs
- crates/hf-gui/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP03 - handsfree entry point and zbus client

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

Requirements: FR-004, FR-005, FR-008, FR-009, FR-010, FR-012, NFR-003, NFR-004. See `spec.md` and `plan.md` in the mission folder.

## Subtasks

### T007
Failing tests first in `highlight_tests.rs`: `Item` and `Rect` validation; `check_items` (none, over 100, bad rect); text clamp (200 and 500, ellipsis, control characters); wire encoding of items to `((i32, i32, i32, i32), String, String)` with `None` as the empty string; `Overlay` with a recording fake backend: default duration from settings when the call gives none, the per-call duration wins, `hide` forwards, a failing backend returns `Ok` and logs one warning per episode, a success ends the episode. Then rewrite `highlight.rs`: `Rect`, `Item`, `HighlightError`, `Highlighter` (show with items, style, duration; hide), `NoHighlight`, `Overlay`; keep `CommandRunner` and `SystemRunner` (doctor uses them) and remove `GdbusHighlighter`.

### T008
`ZbusHighlighter` with `zbus::blocking`: lazy session connection with a 2 s method timeout, `with_connection`, `SetStyle` before `Show`, a Hide timer thread with a generation counter. Integration test `tests/highlight_dbus.rs` starts a private session `dbus-daemon` (skips with a printed note when the binary is missing), serves a recording interface with `zbus::interface`, and asserts what `Show`, `SetStyle` and `Hide` received, that a newer call cancels the older timer, and that a missing service errors within the timeout without failing `Overlay`. Add `zbus` (workspace) to `handsfree/Cargo.toml`.

### T009
`EguiHighlighter` (feature `gui`) forwarding to `hf_gui::highlight_show` and `highlight_hide`; `Overlay::detect(current_desktop, settings)` picks zbus on GNOME, else egui when the gui feature is on and `hf_gui::highlight_supported()` is Ok, else `NoHighlight` with the reason (test through a pure `choose_backend(desktop, supported)` function). Remove `highlight_window`, `HighlightApp` and `viewport_builder` of v1 and their tests from `hf-gui/src/highlight.rs`; keep `highlight_supported` and `session_support`.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
