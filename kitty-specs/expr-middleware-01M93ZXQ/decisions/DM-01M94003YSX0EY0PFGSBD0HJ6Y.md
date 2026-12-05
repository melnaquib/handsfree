# Decision Moment `01M94003YSX0EY0PFGSBD0HJ6Y`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.fail-closed`
- **Input key:** `fail-closed`
- **Status:** `resolved`
- **Created:** `2026-12-05T20:58:13.337984+00:00`
- **Resolved:** `2026-12-05T20:58:15.058175+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What happens for an unknown scheme, a failing evaluator or a value that does not match its kind?

## Options

_(none)_

## Final answer

The call is rejected with an invalid-params error that names the argument, the scheme and the kind; the step never runs with a partly applied override (fail closed).

## Rationale

An unapproved action is the costliest failure; a silently skipped override would run the step with arguments the plan did not intend.

## Change log

- `2026-12-05T20:58:13.337984+00:00` — opened
- `2026-12-05T20:58:15.058175+00:00` — resolved (final_answer="The call is rejected with an invalid-params error that names the argument, the scheme and the kind; the step never runs with a partly applied override (fail closed).")
