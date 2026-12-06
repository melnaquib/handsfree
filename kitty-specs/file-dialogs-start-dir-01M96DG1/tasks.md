# Tasks: File dialogs, optional start directory

Mission `file-dialogs-start-dir-01M96DG1`. Branch `feat/file-dialogs-start-dir`. Single work package.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests: directory applied or not, new signatures | WP01 | |
| T002 | `dialog.rs`: `file_dialog` start_dir, three signatures, docs | WP01 | |
| T003 | Docs: gui.md mention | WP01 | |
| T004 | Gate: fmt, clippy, tests | WP01 | |

## Work Packages

### WP01 - start directory (priority P1)
- Goal: FR-001 to FR-007, NFR-001, NFR-002.
- Included subtasks: T001 T002 T003 T004
- Dependencies: none. Risks: merge overlap with hf-coy.6 in `dialog.rs`; keep the diff to the file dialog functions.

## Dependencies and parallelism

Single package.

## MVP scope

WP01 is the whole mission.
