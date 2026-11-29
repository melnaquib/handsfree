# Tasks: Close a window

Mission `close-window-01M89Q5D`. Branch `feat/close-window` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | ActionKind::CloseWindow and Action::CloseWindow (test first) | WP01 | |
| T002 | Validate the window id, approval text, audit target | WP01 | |
| T003 | Perform: Close button then Element::close() | WP01 | |
| T004 | close_window step and matrix case | WP01 | |
| T005 | Overlay Close button, tests | WP01 | |
| T006 | Docs and gate | WP01 | |

## Work Packages

### WP01 – close_window step (priority P1)
- Goal: the step, through the one enforcement path, with the two layers (FR-001 to FR-006, NFR-001 to NFR-003).
- Included subtasks: T001 T002 T003 T004 T005 T006
- Prompt: `tasks/WP01-close-window.md`
- Dependencies: none. Risks: exhaustive matches; English-only button name.

## Dependencies and parallelism

Single package.

## MVP scope

WP01 is the whole mission.
