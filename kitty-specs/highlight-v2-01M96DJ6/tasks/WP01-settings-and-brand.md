---
work_package_id: WP01
title: Settings, brand defaults and dialog card
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-012
planning_base_branch: feat/highlight-v2
merge_target_branch: feat/highlight-v2
branch_strategy: Planning artifacts for this mission were generated on feat/highlight-v2. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/highlight-v2 unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-highlight-v2-01M96DJ6
base_commit: 0449ce46da07ab005479a9ff61235d0457920ef9
created_at: '2026-12-06T19:39:35.836733+00:00'
subtasks:
- T001
- T002
- T003
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-config/
create_intent: []
execution_mode: code_change
owned_files:
- Cargo.toml
- crates/hf-brand/src/lib.rs
- crates/hf-brand/Cargo.toml
- crates/hf-config/src/lib.rs
- crates/hf-config/Cargo.toml
- crates/hf-config/tests/settings.rs
- crates/hf-gui/src/settings_dialog.rs
- crates/hf-gui/src/settings_dialog_tests.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 - Settings, brand defaults and dialog card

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

Requirements: FR-001, FR-002, FR-003, FR-012. See `spec.md` and `plan.md` in the mission folder.

## Subtasks

### T001
Failing tests first. `hf-brand`: `highlight_defaults()` returns the primary orange `#FF6A13` as border, the same at alpha 0x30 as fill, the same at alpha 0xF2 as label background, `#1A1A1A` as label text; the embedded theme parses. `hf-config`: `parse_color` accepts `#RRGGBB` and `#RRGGBBAA` (any case), refuses `RRGGBB`, `#FFF`, `#GGGGGG`, empty; `Settings::default().highlight` has empty colours, thickness 3, duration 3000 ms; each bad value (colour, thickness 0 or 33, duration 0 or above 600000) names `highlight.<key>` in validate, load and save; a TOML with the table loads; an unknown key is an error; save then load round-trips; `Highlight::style()` returns brand colours for empty values and the configured ones otherwise.

### T002
Add `hf-brand` (embed `brand/themes/handsfree.toml`, `HighlightColors`, `highlight_defaults()`), `hf-config::Highlight` (documented), `HighlightStyle` (`border`, `fill`, `label_text`, `label_background`: `[u8; 4]`; `thickness: u32`; `default_duration: Duration`), `parse_color`, `Highlight::style()`, the `highlight` field on `Settings` and the validation. Add `hf-brand` to `hf-config`'s dependencies. Add `zbus` and `winit` lines to the root `Cargo.toml` `[workspace.dependencies]` (zbus 5 with `default-features = false, features = ["async-io", "blocking-api"]`; winit 0.30 with `default-features = false, features = ["x11"]`). Fix every struct literal of `Settings` in the workspace (`cargo build --workspace --all-targets`).

### T003
Failing test first in `settings_dialog_tests.rs`: the General tab shows the labels of a Highlight card (border colour, fill colour, border thickness, default duration, label text colour, label background colour); an edit of the thickness and a colour is saved and reloaded; a bad colour is refused with `highlight.border_color` in the error and nothing written. Then add one `Highlight` card to tab 0 of `settings_dialog.rs` (text inputs for the colours with the brand default shown as hint text, `DragValue`s for thickness and duration in seconds). Minimal edit: this file is shared with sibling missions.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
