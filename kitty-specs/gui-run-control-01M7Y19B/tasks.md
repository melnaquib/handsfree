# Tasks: Record, pause and stop menu section

Mission `gui-run-control-01M7Y19B`. Branch `feat/gui-run-control` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | State machine (test first) | WP01 | |
| T002 | RunControl trait and placeholder | WP01 | |
| T003 | Menu items and enabled rule | WP01 | |
| T004 | App wiring | WP01 | |
| T005 | Docs and gate | WP01 | |

## Work Packages

### WP01 – Record, pause, stop menu and run control hook (priority P1)
- Goal: Record, Pause and Stop menu items driven by a state machine and a RunControl hook (FR-001..FR-005).
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-run-control-menu.md`
- Dependencies: none. Risks: - Reviewer: the app never records anything itself; it only calls the RunControl hook.

## Dependencies and parallelism

WP01. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
