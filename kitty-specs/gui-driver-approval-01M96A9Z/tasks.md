# Tasks: Driver approval through the GUI

Mission `gui-driver-approval-01M96A9Z`. Branch `feat/gui-driver-approval` (planning base and merge target; the owner merges into `main`).

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests: `human` hook (nothing installed, installed, install twice), `plan_text`, `approve_plan` cases | WP01 | |
| T002 | `StepError::Denied` and `human.rs`: `DialogFn`, `install`, `confirm`, `notify` | WP01 | |
| T003 | `approve_plan` and `plan_text` | WP01 | |
| T004 | Failing tests: a11y `begin_plan` through `run_sequence`, `user_confirm`, `user_notify` | WP02 | |
| T005 | a11y `begin_plan`, `user_confirm`, `user_notify` | WP02 | |
| T006 | handsfree: install the `hf_gui` dialogs in `EguiGui::start` | WP02 | |
| T007 | Docs: help page, drivers README, a11y README | WP02 | |
| T008 | Gate: fmt, clippy `-D warnings`, tests of touched crates | WP02 | |

## Work Packages

### WP01 - Dialog hook and plan approval in hf-driver (priority P1)
- Goal: FR-001 to FR-004, NFR-001, NFR-003.
- Included subtasks: T001 T002 T003
- Dependencies: none.

### WP02 - Accessibility driver, the app and docs (priority P1)
- Goal: FR-005 to FR-009.
- Included subtasks: T004 T005 T006 T007 T008
- Dependencies: WP01.

## Dependencies and parallelism

WP02 needs the API of WP01. Sequential.

## MVP scope

Both packages; WP01 alone changes no behaviour.
