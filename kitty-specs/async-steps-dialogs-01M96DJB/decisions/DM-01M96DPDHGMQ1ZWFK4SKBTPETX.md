# Decision Moment `01M96DPDHGMQ1ZWFK4SKBTPETX`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `plan`
- **Slot key:** `plan.blocking_helper`
- **Input key:** `blocking_helper`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:04.400275+00:00`
- **Resolved:** `2026-12-06T19:36:07.717405+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How do steps run blocking bodies?

## Options

_(none)_

## Final answer

A private pub(crate) async fn blocking(f) in hf-driver-a11y wraps spawn_blocking and maps a JoinError (panic) to StepError::failed; closures own cloned driver/input and resolve the target inside

## Rationale

xa11y elements need not be Send, so resolving inside the closure is the safe shape; one helper keeps all steps alike.

## Change log

- `2026-12-06T19:36:04.400275+00:00` — opened
- `2026-12-06T19:36:07.717405+00:00` — resolved (final_answer="A private pub(crate) async fn blocking(f) in hf-driver-a11y wraps spawn_blocking and maps a JoinError (panic) to StepError::failed; closures own cloned driver/input and resolve the target inside")
