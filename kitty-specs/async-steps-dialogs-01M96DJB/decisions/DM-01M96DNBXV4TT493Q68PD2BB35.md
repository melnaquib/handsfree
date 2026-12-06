# Decision Moment `01M96DNBXV4TT493Q68PD2BB35`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `specify`
- **Slot key:** `specify.async_names`
- **Input key:** `async_names`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:35:29.979819+00:00`
- **Resolved:** `2026-12-06T19:35:33.465634+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What are the async dialog functions called, and do the blocking ones stay?

## Options

_(none)_

## Final answer

ask_async and confirm_async next to the unchanged blocking ask and confirm

## Rationale

Smallest diff in dialog.rs (parallel work edits the file dialogs there); blocking callers keep working; the _async suffix is plain.

## Change log

- `2026-12-06T19:35:29.979819+00:00` — opened
- `2026-12-06T19:35:33.465634+00:00` — resolved (final_answer="ask_async and confirm_async next to the unchanged blocking ask and confirm")
