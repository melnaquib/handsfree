# Decision Moment `01M96DPRYEQ74T7RBRZSEFX182`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `plan`
- **Slot key:** `plan.test_runtime`
- **Input key:** `test_runtime`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:16.078398+00:00`
- **Resolved:** `2026-12-06T19:36:17.867776+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Which tokio test flavor for step tests?

## Options

_(none)_

## Final answer

#[tokio::test] (current thread) everywhere; the no-stall test relies on it

## Rationale

Current thread proves a waiting step or spawn_blocking does not hold the only worker.

## Change log

- `2026-12-06T19:36:16.078398+00:00` — opened
- `2026-12-06T19:36:17.867776+00:00` — resolved (final_answer="#[tokio::test] (current thread) everywhere; the no-stall test relies on it")
