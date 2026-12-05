# Decision Moment `01M940079ZBGK6PDVKS7B4WGSN`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.arg-names`
- **Input key:** `arg-names`
- **Status:** `resolved`
- **Created:** `2026-12-05T20:58:16.767807+00:00`
- **Resolved:** `2026-12-05T20:58:18.469414+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where does the middleware get the argument names of a step for key validation?

## Options

_(none)_

## Final answer

From the tool's input schema: properties minus run_cxt. A key that is not a property, or is run_cxt, is rejected.

## Rationale

One source of truth (the schema the client sees); no second list in the macros.

## Change log

- `2026-12-05T20:58:16.767807+00:00` — opened
- `2026-12-05T20:58:18.469414+00:00` — resolved (final_answer="From the tool's input schema: properties minus run_cxt. A key that is not a property, or is run_cxt, is rejected.")
