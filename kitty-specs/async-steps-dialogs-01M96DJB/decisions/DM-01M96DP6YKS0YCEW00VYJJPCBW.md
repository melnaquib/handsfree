# Decision Moment `01M96DP6YKS0YCEW00VYJJPCBW`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `plan`
- **Slot key:** `plan.approve_timeout`
- **Input key:** `approve_timeout`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:35:57.652001+00:00`
- **Resolved:** `2026-12-06T19:36:01.092036+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Who enforces the plan question timeout?

## Options

_(none)_

## Final answer

approve_plan(steps, calls, mode, timeout) passes Some(timeout) to the hook and wraps the hook future in tokio::time::timeout; elapsed is Denied

## Rationale

A hook that ignores its timeout argument must still not hang the plan; the rfd box stays on screen, which is documented.

## Change log

- `2026-12-06T19:35:57.652001+00:00` — opened
- `2026-12-06T19:36:01.092036+00:00` — resolved (final_answer="approve_plan(steps, calls, mode, timeout) passes Some(timeout) to the hook and wraps the hook future in tokio::time::timeout; elapsed is Denied")
