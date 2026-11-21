# Tasks: Approval dialog

Mission `gui-approval-01M7Y1MT`. Branch `feat/gui-approval` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Channel and default deny (test first) | WP01 | |
| T002 | Only the GUI can answer (test) | WP01 | |
| T003 | Dialog UI (test first) | WP01 | |
| T004 | App, launcher and main wiring | WP01 | |
| T005 | Docs and gate | WP01 | |

## Work Packages

### WP01 – Approval channel, dialog and default deny (priority P1)
- Goal: An approval dialog and request channel where only the GUI can decide and everything defaults to deny (FR-001..FR-006).
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-approval-dialog.md`
- Dependencies: none. Risks: - Reviewer: confirm no code path lets the requester side or an MCP tool produce an Approved decision.

## Dependencies and parallelism

WP01. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
