# Tasks: Expr evaluator and args_overrides middleware

Mission `expr-middleware-01M93ZXQ`. Branch `feat/expr-middleware`. Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

Gate: implementation starts only when mission `step-args-or-expr-01M91XBS` (hf-coy.4) is on `feat/step-args-or-expr` and this branch is rebased on it (`RunContext.args_overrides` exists).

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
| T010 | WP02 |
| T011 | WP02 |
| T012 | WP03 |
| T013 | WP03 |
| T014 | WP03 |
| T015 | WP03 |
| T016 | WP04 |
| T017 | WP04 |
| T018 | WP04 |
| T019 | WP04 |
| T020 | WP04 |
| T021 | WP05 |
| T022 | WP05 |
| T023 | WP05 |

## Work Packages

### WP01 – Evaluator trait and registry (priority P1)
- Goal: Add `ExprEvaluator`, `EvalError` and `ExprRegistry` (one evaluator per scheme) to `hf-driver`, and `Driver::expr_registry()` with an empty default.
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-evaluator-trait-and-registry.md`
- Dependencies: none
- Requirements: FR-001, FR-002

### WP02 – The args_overrides middleware (priority P1)
- Goal: Add `ArgsOverridesMiddleware`: parse, validate keys, evaluate, check kinds, apply all or none; tested with fake evaluators.
- Included subtasks: T006 T007 T008 T009 T010 T011
- Prompt: `tasks/WP02-the-args_overrides-middleware.md`
- Dependencies: WP01
- Requirements: FR-003, FR-005, FR-006, FR-007, FR-008, FR-009

### WP03 – Install the middleware and test it through a server (priority P1)
- Goal: Install the middleware after `CoordMiddleware` in `build_handeye_server`, fill `ArgNames` from the registered tools, and prove the behaviour through a real pmcp server.
- Included subtasks: T012 T013 T014 T015
- Prompt: `tasks/WP03-install-the-middleware-and-test-it-through-a-server.md`
- Dependencies: WP02
- Requirements: FR-004, FR-012

### WP04 – The xa11y evaluators (priority P2)
- Goal: Add `xa11y_selector` and `xa11y_stable_id` evaluators (kind `element`) to `hf-driver-a11y`, supply them from the a11y driver, and test an override through the a11y server.
- Included subtasks: T016 T017 T018 T019 T020
- Prompt: `tasks/WP04-the-xa11y-evaluators.md`
- Dependencies: WP01, WP03
- Requirements: FR-010, FR-011, FR-012

### WP05 – Docs for applied overrides (priority P2)
- Goal: Make `docs/drivers/step-macros.md` and the step docs say that overrides are applied, which schemes exist and which are follow-ups.
- Included subtasks: T021 T022 T023
- Prompt: `tasks/WP05-docs-for-applied-overrides.md`
- Dependencies: WP03, WP04
- Requirements: FR-013

## Parallelization

WP01 first, then WP02, then WP03. WP04 can start after WP01 (its unit tests) but its server test needs WP03. WP05 last. MVP: WP01, WP02, WP03. Follow-ups, not in this mission: `cel`, `xa11y_app`, `xa11y_pid`, kinds `window` and `desktop` for xa11y, batch steps `nodes_trees` and `nodes_infos`, evaluator timeouts.
