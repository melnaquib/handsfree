# Decision Moment `01M7ZTGQ614H3PN0PPK9XG8FEV`

- **Mission:** `driver-a11y-actions-01M7ZTG2`
- **Origin flow:** `specify`
- **Slot key:** `specify.scope.launch-mechanism`
- **Input key:** `launch_mechanism`
- **Status:** `resolved`
- **Created:** `2026-11-21T19:49:46.305708+00:00`
- **Resolved:** `2026-11-25T14:48:42.006748+00:00`
- **Opened by:** `cli`
- **Other answer:** `false`

## Question

How does Launch/open start programs without a shell and without a new crate?

## Options

- std Command spawn of the program (no shell) plus opener for files/URLs
- Unsupported until the owner approves a launcher crate
- Other

## Final answer

No standalone crate for launching processes; launch and open are driver steps; open uses the existing opener crate; launch uses std::process::Command.

## Rationale

_(none)_

## Change log

- `2026-11-21T19:49:46.305708+00:00` — opened
- `2026-11-25T14:48:42.006748+00:00` — resolved (final_answer="No standalone crate for launching processes; launch and open are driver steps; open uses the existing opener crate; launch uses std::process::Command.")
