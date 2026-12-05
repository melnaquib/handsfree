# Decision Moment `01M944TFXDFEJRPVSDNVTQNV3A`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.driver-id`
- **Input key:** `driver-id`
- **Status:** `resolved`
- **Created:** `2026-12-05T22:22:31.853048+00:00`
- **Resolved:** `2026-12-05T22:22:33.527097+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What is the accessibility driver's id, and how does it relate to run_cxt.driver_id?

## Options

_(none)_

## Final answer

The id is xa11y. A plan's run_cxt.driver_id must equal Driver::id() of the driver that owns the tool.

## Rationale

Owner answer 2026-12-05; the middleware finds the driver by this id.

## Change log

- `2026-12-05T22:22:31.853048+00:00` — opened
- `2026-12-05T22:22:33.527097+00:00` — resolved (final_answer="The id is xa11y. A plan's run_cxt.driver_id must equal Driver::id() of the driver that owns the tool.")
