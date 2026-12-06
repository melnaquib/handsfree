# Decision Moment `01M96DGKF1695MPVAC3GQFXS62`

- **Mission:** `file-dialogs-start-dir-01M96DG1`
- **Origin flow:** `specify`
- **Slot key:** `specify.invalid_dir`
- **Input key:** `invalid_dir`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:32:53.857212+00:00`
- **Resolved:** `2026-12-06T19:32:57.177326+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What happens when the start directory does not exist or is not a directory?

## Options

_(none)_

## Final answer

Passed to rfd unchanged; no validation, no error

## Rationale

The OS dialog falls back to its default folder; the functions return only Option and a check would add a failure mode nobody handles.

## Change log

- `2026-12-06T19:32:53.857212+00:00` — opened
- `2026-12-06T19:32:57.177326+00:00` — resolved (final_answer="Passed to rfd unchanged; no validation, no error")
