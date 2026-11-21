# Tasks: Settings dialog

Mission `gui-settings-dialog-01M7Y04J`. Branch `feat/gui-settings-dialog` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | SettingsDialog state and try_save | WP01 | |
| T002 | Dialog UI | WP01 | |
| T003 | Headless UI tests | WP01 | |
| T004 | Menu item and app window | WP01 | |
| T005 | Docs and gate | WP01 | |

## Work Packages

### WP01 – Settings dialog and menu entry (priority P1)
- Goal: A Settings dialog that shows and saves every setting, opened from the menu (FR-001..FR-006).
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-settings-dialog.md`
- Dependencies: none. Risks: - Reviewer: no test writes the real settings path; no pasted key is shown in any message.

## Dependencies and parallelism

WP01. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
