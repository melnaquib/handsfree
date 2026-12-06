---
work_package_id: WP01
title: Start directory
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-006
- FR-007
- NFR-001
- NFR-002
planning_base_branch: feat/file-dialogs-start-dir
merge_target_branch: feat/file-dialogs-start-dir
branch_strategy: Planning artifacts for this mission were generated on feat/file-dialogs-start-dir. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/file-dialogs-start-dir unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-file-dialogs-start-dir-01M96DG1
base_commit: 39debccb841c81b2293afbf4030da2b317b0445f
created_at: '2026-12-06T19:34:12.252289+00:00'
subtasks:
- T001
- T002
- T003
- T004
phase: Implementation
history:
- at: '2026-12-06T18:45:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/hf-gui/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- crates/hf-gui/src/dialog.rs
- crates/hf-gui/src/dialog_tests.rs
- docs/tech-stack/gui.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Start directory

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/file-dialogs-start-dir`
- **Merge target branch**: `feat/file-dialogs-start-dir`

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No new crate, no new rfd feature. No `OrExpr`.
- Read first: `kitty-specs/file-dialogs-start-dir-01M96DG1/spec.md` and `plan.md`.

## Subtasks

### T001 – Tests first
In `dialog_tests.rs`: `file_dialog` with `Some(dir)` shows the directory in its debug output and with `None` does not; the three functions coerce to fn-pointer types with `Option<&Path>` after filters and before the timeout.

### T002 – Functions
`file_dialog(title, filters, start_dir)` calls `set_directory` when `Some`. `pick_file`, `pick_files`, `save_file` gain `start_dir: Option<&Path>` after `filters`, before `timeout`; document it (not validated, OS falls back) and update the module docs. Keep the diff to these functions: another mission edits `ask` and `confirm` in the same file.

### T003 – Docs
`docs/tech-stack/gui.md`: one-line mention of the optional start directory.

### T004 – Gate
`cargo fmt`; `cargo clippy -p hf-gui --all-targets -- -D warnings`; `cargo test -p hf-gui`.

## Definition of Done

- All three functions take the optional directory, documented, tested as far as possible; gate passes.

## Reviewer guidance

- No test opens a dialog. Check the diff stays within the file dialog functions and docs say the dialogs are unverified on a desktop.

## Activity Log

- 2026-12-06T18:45:00Z – system – Prompt generated via /spec-kitty.tasks
