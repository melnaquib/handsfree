# Decision Moment `01M91XBZ3428TTYB2VNQ2NFEW8`

- **Mission:** `step-args-or-expr-01M91XBS`
- **Origin flow:** `specify`
- **Slot key:** `specify.scope.where-wrapped`
- **Input key:** `or_expr_placement`
- **Status:** `resolved`
- **Created:** `2026-12-05T01:33:46.980415+00:00`
- **Resolved:** `2026-12-05T01:46:10.290081+00:00`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Who wraps step arguments in OrExpr: the step author in the input struct, or the step macros?

## Options

- Step author writes OrExpr<T> in input structs
- Macros wrap every field automatically
- Other

## Final answer

The step_ macros (step_read/step_act chain) convert every step Args field to OrExpr; step authors keep plain types

## Rationale

_(none)_

## Change log

- `2026-12-05T01:33:46.980415+00:00` — opened
- `2026-12-05T01:46:10.290081+00:00` — resolved (final_answer="The step_ macros (step_read/step_act chain) convert every step Args field to OrExpr; step authors keep plain types")
