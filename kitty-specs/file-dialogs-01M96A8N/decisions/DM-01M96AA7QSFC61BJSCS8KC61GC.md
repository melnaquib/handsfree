# Decision Moment `01M96AA7QSFC61BJSCS8KC61GC`

- **Mission:** `file-dialogs-01M96A8N`
- **Origin flow:** `specify`
- **Slot key:** `specify.return_type`
- **Input key:** `return_type`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:36:59.513552+00:00`
- **Resolved:** `2026-12-06T18:37:01.266874+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What do the dialogs return, and how are cancel and timeout told apart?

## Options

_(none)_

## Final answer

Option<PathBuf> / Option<Vec<PathBuf>>; None is cancel or timeout, not told apart

## Rationale

Plain std types, no new type; callers treat both as no choice, like confirm treats a timeout as no.

## Change log

- `2026-12-06T18:36:59.513552+00:00` — opened
- `2026-12-06T18:37:01.266874+00:00` — resolved (final_answer="Option<PathBuf> / Option<Vec<PathBuf>>; None is cancel or timeout, not told apart")
