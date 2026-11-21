# Decision Moment `01M7ZTGQ614H3PN0PPK9XG8FEV`

- **Mission:** `driver-a11y-actions-01M7ZTG2`
- **Origin flow:** `specify`
- **Slot key:** `specify.scope.launch-mechanism`
- **Input key:** `launch_mechanism`
- **Status:** `deferred`
- **Created:** `2026-11-21T19:49:46.305708+00:00`
- **Resolved:** `2026-11-21T19:49:55.148815+00:00`
- **Opened by:** `cli`
- **Other answer:** `false`

## Question

How does Launch/open start programs without a shell and without a new crate?

## Options

- std Command spawn of the program (no shell) plus opener for files/URLs
- Unsupported until the owner approves a launcher crate
- Other

## Final answer

_(none)_

## Rationale

Default applied: std Command spawn (no shell) for programs, opener (already a workspace dependency) for files and URLs; owner may change.

## Change log

- `2026-11-21T19:49:46.305708+00:00` — opened
- `2026-11-21T19:49:55.148815+00:00` — deferred
