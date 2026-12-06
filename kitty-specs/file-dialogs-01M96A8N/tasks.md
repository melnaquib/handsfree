# Tasks: File dialogs, pick and save

Mission `file-dialogs-01M96A8N`. Branch `feat/file-dialogs` (planning base and merge target). Single work package.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests: `filter_extensions` cases, `wait` with path results, signature checks | WP01 | |
| T002 | `dialog.rs`: `filter_extensions`, `file_dialog`, `pick_file`, `pick_files`, `save_file`; re-export in `lib.rs` | WP01 | |
| T003 | Docs: tech-stack README row, gui.md function list | WP01 | |
| T004 | Gate: cargo fmt, clippy, tests for hf-gui | WP01 | |

## Work Packages

### WP01 - file dialog functions (priority P1)
- Goal: the three functions and their pure helper (FR-001 to FR-008, NFR-001, NFR-002).
- Included subtasks: T001 T002 T003 T004
- Dependencies: none. Risks: dialogs cannot be shown in tests.

## Dependencies and parallelism

Single package.

## MVP scope

WP01 is the whole mission.
