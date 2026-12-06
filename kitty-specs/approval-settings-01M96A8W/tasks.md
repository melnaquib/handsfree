# Tasks: Approval timeout and sequence approval settings

Mission `approval-settings-01M96A8W`. Branch `feat/approval-settings`. Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | WP |
|----|----|
| T001 | WP01 |
| T002 | WP01 |
| T003 | WP01 |
| T004 | WP02 |
| T005 | WP02 |
| T006 | WP03 |
| T007 | WP03 |
| T008 | WP03 |
| T009 | WP03 |
| T010 | WP04 |

## Work Packages

### WP01 - Settings keys and validation (priority P1)
- Goal: `SequenceApproval`, `Run.approval_timeout_secs` (120), `Run.sequence_approval` (at_start), `Run::approval_timeout()`, validation of 0, tests for defaults, parsing, unknown keys and round trip.
- Included subtasks: T001 T002 T003
- Prompt: `tasks/WP01-settings-keys-and-validation.md`
- Dependencies: none
- Requirements: FR-001, FR-002

### WP02 - Settings dialog (priority P1)
- Goal: the Run card shows "Approval timeout (s)" and "Sequence approval"; saving validates.
- Included subtasks: T004 T005
- Prompt: `tasks/WP02-settings-dialog.md`
- Dependencies: WP01
- Requirements: FR-003

### WP03 - Driver and host (priority P1)
- Goal: `From<SequenceApproval> for ApprovalMode`; `A11yDriver::with_approval`, `approval_timeout`, `sequence_approval`; `RunConfig` fields and `a11y_driver()`.
- Included subtasks: T006 T007 T008 T009
- Prompt: `tasks/WP03-driver-and-host.md`
- Dependencies: WP01
- Requirements: FR-004, FR-005

### WP04 - Docs (priority P2)
- Goal: the docs list the two settings and the driver constructor.
- Included subtasks: T010
- Prompt: `tasks/WP04-docs.md`
- Dependencies: WP02, WP03
- Requirements: FR-006

## Parallelization

WP01 first. WP02 and WP03 can run together after it. WP04 last. MVP: WP01 and WP03.
