# Decision Moment `01M922AMF2F8N44N2J3SQEGMEX`

- **Mission:** `step-args-or-expr-01M91XBS`
- **Origin flow:** `specify`
- **Slot key:** `specify.design.input-macro`
- **Input key:** `input_macro`
- **Status:** `resolved`
- **Created:** `2026-12-05T03:00:26.210434+00:00`
- **Resolved:** `2026-12-05T03:00:27.826307+00:00`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where are run_cxt added and fields wrapped in OrExpr?

## Options

_(none)_

## Final answer

step_read_input and step_act_input both call a new third macro step_input that modifies the input struct: adds run_cxt: Option<RunContext> as last field and wraps every other field in OrExpr

## Rationale

_(none)_

## Change log

- `2026-12-05T03:00:26.210434+00:00` — opened
- `2026-12-05T03:00:27.826307+00:00` — resolved (final_answer="step_read_input and step_act_input both call a new third macro step_input that modifies the input struct: adds run_cxt: Option<RunContext> as last field and wraps every other field in OrExpr")
