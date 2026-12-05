# Decision Moment `01M93ZZT3T6H3S8VG3E3FDTT1M`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.placement`
- **Input key:** `placement`
- **Status:** `resolved`
- **Created:** `2026-12-05T20:58:03.258821+00:00`
- **Resolved:** `2026-12-05T20:58:04.947389+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where do the evaluator trait, registry and middleware live?

## Options

_(none)_

## Final answer

Trait, registry and middleware live in hf-driver (platform neutral, next to CoordMiddleware); the xa11y evaluators live in hf-driver-a11y.

## Rationale

hf-driver already holds CoordMiddleware and depends on pmcp and hf-core; xa11y code must stay in the a11y crate.

## Change log

- `2026-12-05T20:58:03.258821+00:00` — opened
- `2026-12-05T20:58:04.947389+00:00` — resolved (final_answer="Trait, registry and middleware live in hf-driver (platform neutral, next to CoordMiddleware); the xa11y evaluators live in hf-driver-a11y.")
