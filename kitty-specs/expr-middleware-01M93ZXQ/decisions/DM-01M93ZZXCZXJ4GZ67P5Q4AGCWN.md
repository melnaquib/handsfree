# Decision Moment `01M93ZZXCZXJ4GZ67P5Q4AGCWN`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.order`
- **Input key:** `order`
- **Status:** `resolved`
- **Created:** `2026-12-05T20:58:06.623370+00:00`
- **Resolved:** `2026-12-05T20:58:08.326010+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

When does the override middleware run relative to CoordMiddleware?

## Options

_(none)_

## Final answer

After CoordMiddleware (pmcp priority above 50): step_turn has finished, then overrides are evaluated, then the tool reads its input.

## Rationale

step_turn waits for the run's turn; an expression may read results of earlier steps, so evaluation must come after the wait.

## Change log

- `2026-12-05T20:58:06.623370+00:00` — opened
- `2026-12-05T20:58:08.326010+00:00` — resolved (final_answer="After CoordMiddleware (pmcp priority above 50): step_turn has finished, then overrides are evaluated, then the tool reads its input.")
