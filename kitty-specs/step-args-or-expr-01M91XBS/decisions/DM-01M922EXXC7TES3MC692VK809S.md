# Decision Moment `01M922EXXC7TES3MC692VK809S`

- **Mission:** `step-args-or-expr-01M91XBS`
- **Origin flow:** `specify`
- **Slot key:** `specify.scope.step-body-view`
- **Input key:** `step_body_view`
- **Status:** `resolved`
- **Created:** `2026-12-05T03:02:46.956406+00:00`
- **Resolved:** `2026-12-05T09:09:43.224346+00:00`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What does a step body receive for an OrExpr field until the middleware exists?

## Options

_(none)_

## Final answer

Macro-generated unwrap before the body: Val passes, Expr returns Unsupported; step bodies keep plain types; middleware later resolves Exprs

## Rationale

_(none)_

## Change log

- `2026-12-05T03:02:46.956406+00:00` — opened
- `2026-12-05T09:09:43.224346+00:00` — resolved (final_answer="Macro-generated unwrap before the body: Val passes, Expr returns Unsupported; step bodies keep plain types; middleware later resolves Exprs")
