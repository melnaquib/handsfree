# Decision Moment `01M96AAEP6R7JPGEN53CBNY6G3`

- **Mission:** `file-dialogs-01M96A8N`
- **Origin flow:** `specify`
- **Slot key:** `specify.filter_norm`
- **Input key:** `filter_norm`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:37:06.630699+00:00`
- **Resolved:** `2026-12-06T18:37:08.517090+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How are extensions in filters written?

## Options

_(none)_

## Final answer

Plain &[(&str,&[&str])]; leading '*.' or '.' stripped, empty filters dropped, pure helper

## Rationale

Forgiving input, rfd wants bare extensions; keeps filter type plain per the ticket.

## Change log

- `2026-12-06T18:37:06.630699+00:00` — opened
- `2026-12-06T18:37:08.517090+00:00` — resolved (final_answer="Plain &[(&str,&[&str])]; leading '*.' or '.' stripped, empty filters dropped, pure helper")
