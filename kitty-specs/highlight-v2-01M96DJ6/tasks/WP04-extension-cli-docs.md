---
work_package_id: WP04
title: Extension, CLI and docs
dependencies:
- WP03
requirement_refs:
- FR-006
- FR-011
- FR-013
- NFR-001
planning_base_branch: feat/highlight-v2
merge_target_branch: feat/highlight-v2
branch_strategy: Planning artifacts for this mission were generated on feat/highlight-v2. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/highlight-v2 unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-highlight-v2-01M96DJ6
base_commit: 0449ce46da07ab005479a9ff61235d0457920ef9
created_at: '2026-12-06T19:54:23.669355+00:00'
subtasks:
- T010
- T011
- T012
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- docs/adr/0008-highlight-overlay.md
execution_mode: code_change
owned_files:
- crates/handsfree/extension/extension.js
- crates/handsfree/extension/metadata.json
- crates/handsfree/src/config.rs
- crates/handsfree/src/main.rs
- crates/handsfree/src/doctor.rs
- crates/handsfree/src/doctor_tests.rs
- docs/tech-stack/gui.md
- docs/adr/0008-highlight-overlay.md
- docs/adr/README.md
- help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP04 - Extension, CLI and docs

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

Requirements: FR-006, FR-011, FR-013, NFR-001. See `spec.md` and `plan.md` in the mission folder.

## Subtasks

### T010
Rewrite `extension.js` for `Show(a((iiii)ss))`, `SetStyle(ssiss)` and `Hide()`: a pool of St.Widget (border and fill from the style), one St.BoxLayout label per labelled item above the rectangle (title bold, description below, label colours from the style), all `reactive: false` and out of the input region; the interface XML matches the Rust encoding. Update `metadata.json` text. Syntax-check it with node if node exists. Not runnable here (no GNOME): the report says so.

### T011
Failing tests first in `config.rs`: `highlight X Y W H [SECONDS] [--title T] [--descr D]` parses (title and descr optional, in any order after the numbers); a missing value after `--title` is a usage error naming it; the old forms still parse. `main.rs`: build an `Overlay` from the settings, call it with one item, sleep for the duration, hide; on a desktop without the extension print the reason and exit with failure.

### T012
Docs: `docs/tech-stack/gui.md` (architecture, settings, platforms, untested parts), `help/README.md` (settings and CLI), ADR 0008 from the template (extension over D-Bus with zbus vs the gdbus tool, egui in the tray on its own thread vs a process per call, SetStyle), `docs/adr/README.md` index row, doctor text if it mentions the old interface. Minimal edits to shared tables.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
