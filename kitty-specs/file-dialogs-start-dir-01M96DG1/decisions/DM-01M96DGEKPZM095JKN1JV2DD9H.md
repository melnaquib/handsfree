# Decision Moment `01M96DGEKPZM095JKN1JV2DD9H`

- **Mission:** `file-dialogs-start-dir-01M96DG1`
- **Origin flow:** `specify`
- **Slot key:** `specify.param_position`
- **Input key:** `param_position`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:32:48.886254+00:00`
- **Resolved:** `2026-12-06T19:32:50.547448+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where does the start directory parameter go?

## Options

_(none)_

## Final answer

start_dir: Option<&Path> after filters and before timeout

## Rationale

Timeout stays last as in ask and confirm; file_name stays first in save_file.

## Change log

- `2026-12-06T19:32:48.886254+00:00` — opened
- `2026-12-06T19:32:50.547448+00:00` — resolved (final_answer="start_dir: Option<&Path> after filters and before timeout")
