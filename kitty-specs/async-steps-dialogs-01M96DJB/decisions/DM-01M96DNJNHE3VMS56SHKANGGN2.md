# Decision Moment `01M96DNJNHE3VMS56SHKANGGN2`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `specify`
- **Slot key:** `specify.tokio_in_gui`
- **Input key:** `tokio_in_gui`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:35:36.881241+00:00`
- **Resolved:** `2026-12-06T19:35:40.416921+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Is a tokio edge for hf-gui a new dependency needing owner approval?

## Options

_(none)_

## Final answer

No new crate: tokio is already a workspace dependency; hf-gui gets it with features sync and time only; flagged in the report

## Rationale

The owner asked for a oneshot and tokio::time::timeout, which are tokio's. Cargo.lock changes by one dependency edge.

## Change log

- `2026-12-06T19:35:36.881241+00:00` — opened
- `2026-12-06T19:35:40.416921+00:00` — resolved (final_answer="No new crate: tokio is already a workspace dependency; hf-gui gets it with features sync and time only; flagged in the report")
