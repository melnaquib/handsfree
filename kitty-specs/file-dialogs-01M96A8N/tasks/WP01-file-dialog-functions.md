---
work_package_id: WP01
title: File dialog functions
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-006
- FR-007
- FR-008
- NFR-001
- NFR-002
planning_base_branch: feat/file-dialogs
merge_target_branch: feat/file-dialogs
branch_strategy: Planning artifacts for this mission were generated on feat/file-dialogs. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/file-dialogs unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-file-dialogs-01M96A8N
base_commit: a152523b46a1029757b293445cdbd51f12aa0485
created_at: '2026-12-06T18:38:41.053808+00:00'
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
- crates/hf-gui/src/lib.rs
- docs/tech-stack/README.md
- docs/tech-stack/gui.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – File dialog functions

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/file-dialogs`
- **Merge target branch**: `feat/file-dialogs`

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No new crate, no new rfd feature. No `OrExpr`.
- Read first: `kitty-specs/file-dialogs-01M96A8N/spec.md` and `plan.md`.

## Subtasks

### T001 – Tests first
In `dialog_tests.rs`: `filter_extensions` strips `*.` and `.`, trims, drops empties; `wait` returns `Some(Some(path))`/`None` for path results and `None` on timeout; the three functions coerce to their expected fn-pointer types.

### T002 – Functions
`pick_file`, `pick_files`, `save_file` as in plan.md, over private `file_dialog` and `filter_extensions`; run via `wait`. Document each, saying what is untested and that `None` is cancel or timeout. Re-export from `lib.rs`.

### T003 – Docs
`docs/tech-stack/README.md` message dialogs row and `docs/tech-stack/gui.md` rule 2 list the functions (one-line edits).

### T004 – Gate
`cargo fmt`; `cargo clippy -p hf-gui --all-targets -- -D warnings`; `cargo test -p hf-gui`.

## Definition of Done

- All three functions public, documented, tested as far as possible; gate passes.

## Reviewer guidance

- No test opens a dialog. Check docs say the dialogs are unverified on a desktop.

## Activity Log

- 2026-12-06T18:45:00Z – system – Prompt generated via /spec-kitty.tasks
