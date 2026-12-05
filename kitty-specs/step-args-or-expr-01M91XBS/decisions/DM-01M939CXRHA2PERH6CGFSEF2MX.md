# Decision Moment `01M939CXRHA2PERH6CGFSEF2MX`

- **Mission:** `step-args-or-expr-01M91XBS`
- **Origin flow:** `specify`
- **Slot key:** `specify.design.override-map`
- **Input key:** `override_design`
- **Status:** `resolved`
- **Created:** `2026-12-05T14:23:15.729105+00:00`
- **Resolved:** `2026-12-05T14:23:17.403542+00:00`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Which design: wrapped fields, override map, or both?

## Options

_(none)_

## Final answer

Override map: RunContext gets args_overrides: map string => Expr; step inputs stay plain; the middleware (later) evaluates and replaces arguments before the input is read

## Rationale

_(none)_

## Change log

- `2026-12-05T14:23:15.729105+00:00` — opened
- `2026-12-05T14:23:17.403542+00:00` — resolved (final_answer="Override map: RunContext gets args_overrides: map string => Expr; step inputs stay plain; the middleware (later) evaluates and replaces arguments before the input is read")
