# Decision Moment `01M96DP03PRQKX3ZGTWF0PXSF5`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `plan`
- **Slot key:** `plan.begin_plan_async`
- **Input key:** `begin_plan_async`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:35:50.646389+00:00`
- **Resolved:** `2026-12-06T19:35:54.186532+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

approve_plan awaits the human: what happens to Driver::begin_plan and run_sequence?

## Options

_(none)_

## Final answer

begin_plan becomes an RPITIT returning impl Future + Send; run_sequence becomes async fn; sequence steps stay sync

## Rationale

The plan question needs a timeout wait, which can only be awaited; the old StepSet path keeps its sync steps (registering steps there is out of scope).

## Change log

- `2026-12-06T19:35:50.646389+00:00` — opened
- `2026-12-06T19:35:54.186532+00:00` — resolved (final_answer="begin_plan becomes an RPITIT returning impl Future + Send; run_sequence becomes async fn; sequence steps stay sync")
