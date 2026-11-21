# Tasks: Help menu item

Mission `gui-help-01M7Y0Y4`. Branch `feat/gui-help` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Dependency | WP01 | |
| T002 | Resolve and open (test first) | WP01 | |
| T003 | Menu item and app wiring | WP01 | |
| T004 | Docs and gate | WP01 | |

## Work Packages

### WP01 – Help item opening the user docs (priority P1)
- Goal: A Help menu item that opens docs/help/README.md or the project help URL (FR-001..FR-004).
- Included subtasks: T001 T002 T003 T004
- Prompt: `tasks/WP01-help-item.md`
- Dependencies: none. Risks: - Reviewer: no test launches a real program; the opened target is only the docs file or the URL.

## Dependencies and parallelism

WP01. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
