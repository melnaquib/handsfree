# Tasks: Expr evaluator and args_overrides middleware

Mission `expr-middleware-01M93ZXQ`. Branch `feat/expr-middleware`. Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Done: first slice (not work packages)

The coordination skeleton was built before these work packages were written, in commits `dce0dde` (progress, `step_turn`, `eval_overrides`), `75bedfd` (one `CoordMiddleware` for all drivers, found by `run_cxt.driver_id`; `Driver::id`, `descr`, `report_progress`, `coord_hooks`; ADR 0007 and `docs/drivers/architecture.md`) and `2db006c` (cleanup). It covers FR-001 to FR-005. The earlier plan with an evaluator registry, a per-scheme trait and a separate override middleware is dropped.

## Subtask Index

| ID | WP |
|----|----|
| T001 | WP01 |
| T002 | WP01 |
| T003 | WP01 |
| T004 | WP01 |
| T005 | WP01 |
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

## Work Packages

### WP01 – Override evaluation in the xa11y driver (priority P1)
- Goal: The xa11y driver's `eval_overrides` reads `run_cxt.args_overrides`, evaluates each `Expr` by scheme, checks the value against the kind, replaces the arguments all or none, and fails with an error that names argument, scheme and kind.
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-override-evaluation-in-the-xa11y-driver.md`
- Dependencies: none
- Requirements: FR-006, FR-008, FR-009

### WP02 – Key validation (priority P1, blocked on an open decision)
- Goal: Reject an override key that is not an argument of the step or is `run_cxt`, listing the valid arguments; the argument names come from the tool's input schema. Where it lives (shared helper or driver `eval_expr` hook) is the deferred decision 01M944TSZBXS4S0KZWJCQ442XT.
- Included subtasks: T006 T007 T008 T009
- Prompt: `tasks/WP02-key-validation.md`
- Dependencies: WP01
- Requirements: FR-007

### WP03 – The xa11y schemes (priority P2)
- Goal: `xa11y_selector` and `xa11y_stable_id` (kind `element`) produce selector strings for `Target` arguments.
- Included subtasks: T010 T011 T012 T013
- Prompt: `tasks/WP03-the-xa11y-schemes.md`
- Dependencies: WP01
- Requirements: FR-010, FR-011

### WP04 – Docs and regression run (priority P2)
- Goal: `docs/drivers/step-macros.md` and the step docs say overrides are applied by the driver's `eval_overrides`, list the schemes that exist and the follow-ups; the whole workspace passes.
- Included subtasks: T014 T015 T016
- Prompt: `tasks/WP04-docs-and-regression-run.md`
- Dependencies: WP02, WP03
- Requirements: FR-012

## Parallelization

WP01 first. WP02 and WP03 can run together after it (WP02 only after the owner answers the open decision). WP04 last. MVP: WP01 and WP03.

## Follow-ups (not planned here)

`cel` scheme (variables undefined in ADR 0002), `xa11y_app` and `xa11y_pid` schemes, kinds `window` and `desktop` for the xa11y schemes, batch steps `nodes_trees` and `nodes_infos`, replacing the 5 s `step_turn` stub and the `report_progress` stub (when the owner says), removing the unused `hf_core::OrExpr`.
