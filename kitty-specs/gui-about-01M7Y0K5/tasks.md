# Tasks: About dialog

Mission `gui-about-01M7Y0K5`. Branch `feat/gui-about` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | AboutInfo (test first) | WP01 | |
| T002 | About window UI | WP01 | |
| T003 | Menu item and app wiring | WP01 | |
| T004 | Docs and gate | WP01 | |

## Work Packages

### WP01 – About window and menu entry (priority P1)
- Goal: An About window with name, version, licence and link, opened from the menu (FR-001..FR-004).
- Included subtasks: T001 T002 T003 T004
- Prompt: `tasks/WP01-about-dialog.md`
- Dependencies: none. Risks: - Reviewer: no hard-coded version text; the window does nothing but display.

## Dependencies and parallelism

WP01. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
