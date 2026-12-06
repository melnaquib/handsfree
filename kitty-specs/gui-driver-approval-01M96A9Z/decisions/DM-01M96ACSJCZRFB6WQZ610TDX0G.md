# Decision Moment `01M96ACSJCZRFB6WQZ610TDX0G`

- **Mission:** `gui-driver-approval-01M96A9Z`
- **Origin flow:** `specify`
- **Slot key:** `specify.approval.host_hook`
- **Input key:** `host_hook`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:38:23.308426+00:00`
- **Resolved:** `2026-12-06T18:38:25.233747+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How does the host give hf-driver its dialogs without hf-driver depending on hf-gui?

## Options

_(none)_

## Final answer

Two plain fn pointers (confirm, notify) installed once through hf_driver::human::install; no struct, no trait.

## Rationale

gui.md rule 2: plain functions.

## Change log

- `2026-12-06T18:38:23.308426+00:00` — opened
- `2026-12-06T18:38:25.233747+00:00` — resolved (final_answer="Two plain fn pointers (confirm, notify) installed once through hf_driver::human::install; no struct, no trait.")
