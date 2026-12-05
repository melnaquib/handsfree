# Decision Moment `01M9400APPGKB1FESDBPQTMSDB`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.kinds`
- **Input key:** `kinds`
- **Status:** `resolved`
- **Created:** `2026-12-05T20:58:20.246183+00:00`
- **Resolved:** `2026-12-05T20:58:21.871340+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What does an evaluator return and how is the kind checked?

## Options

_(none)_

## Final answer

An evaluator returns a JSON value. Kinds desktop, window, element and string need a JSON string (for element kinds a selector string); bool needs a boolean; json accepts any value. Whether the value fits the argument's type is checked by the step's normal deserialization.

## Rationale

Keeps the middleware generic; the kind is the contract between the plan author and the evaluator.

## Change log

- `2026-12-05T20:58:20.246183+00:00` — opened
- `2026-12-05T20:58:21.871340+00:00` — resolved (final_answer="An evaluator returns a JSON value. Kinds desktop, window, element and string need a JSON string (for element kinds a selector string); bool needs a boolean; json accepts any value. Whether the value fits the argument's type is checked by the step's normal deserialization.")
