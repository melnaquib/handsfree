# Tasks: Step arguments accept a value or an Expr

Mission `step-args-or-expr-01M91XBS`. Branch `feat/step-args-or-expr`. Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | WP |
|----|----|
| T001 | WP01 |
| T002 | WP01 |
| T003 | WP01 |
| T004 | WP01 |
| T005 | WP02 |
| T006 | WP02 |
| T007 | WP02 |
| T008 | WP02 |
| T009 | WP02 |
| T010 | WP03 |
| T011 | WP03 |
| T012 | WP03 |
| T013 | WP03 |
| T014 | WP04 |
| T015 | WP04 |
| T016 | WP04 |
| T017 | WP04 |
| T018 | WP05 |
| T019 | WP05 |
| T020 | WP05 |

## Work Packages

### WP01 – Run context overrides and Expr docs (priority P1)
- Goal: Add the optional `args_overrides` map to `RunContext` and document `Expr`'s `scheme` and `kind` values.
- Included subtasks: T001 T002 T003 T004
- Prompt: `tasks/WP01-run-context-overrides-and-expr-docs.md`
- Dependencies: none
- Requirements: FR-003, FR-006, FR-009

### WP02 – The step_input macro (priority P1)
- Goal: Add `step_input`, called by `step_read_input` and `step_act_input`, which appends `run_cxt: Option<::hf_core::RunContext>` as the last field of a step input struct.
- Included subtasks: T005 T006 T007 T008 T009
- Prompt: `tasks/WP02-the-step_input-macro.md`
- Dependencies: WP01
- Requirements: FR-001, FR-002, FR-004

### WP03 – Target is an xa11y selector string (priority P1)
- Goal: Make `Target` a plain string, an xa11y selector, that the step passes to xa11y; the `Element` and `Expr` variants go.
- Included subtasks: T010 T011 T012 T013
- Prompt: `tasks/WP03-target-is-an-xa11y-selector-string.md`
- Dependencies: none
- Requirements: FR-007

### WP04 – Migrate a11y step inputs to the tags (priority P1)
- Goal: Remove the hand-written `run_cxt` from all 15 step inputs and prove through a real server that `run_cxt` is last and `args_overrides` is ignored.
- Included subtasks: T014 T015 T016 T017
- Prompt: `tasks/WP04-migrate-a11y-step-inputs-to-the-tags.md`
- Dependencies: WP01, WP02, WP03
- Requirements: FR-005, FR-008

### WP05 – Docs for overrides and expressions (priority P1)
- Goal: Make the generated step docs and `docs/drivers/step-macros.md` explain `scheme`, `kind` and argument overrides truthfully.
- Included subtasks: T018 T019 T020
- Prompt: `tasks/WP05-docs-for-overrides-and-expressions.md`
- Dependencies: WP02
- Requirements: FR-009

## Parallelization

WP01 and WP03 are independent and can run together. WP02 follows WP01. WP04 needs WP01, WP02 and WP03. WP05 follows WP02. MVP: WP01, WP02 and WP04.
