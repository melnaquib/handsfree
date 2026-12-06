# Decision Moment `01M96ADJFMW5K13Q8SS0V4WA3A`

- **Mission:** `gui-driver-approval-01M96A9Z`
- **Origin flow:** `specify`
- **Slot key:** `specify.approval.denied_error`
- **Input key:** `denied_error`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:38:48.820140+00:00`
- **Resolved:** `2026-12-06T18:38:50.718986+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How is a denial reported?

## Options

_(none)_

## Final answer

New StepError::Denied(String).

## Rationale

Distinct from Failed so callers can tell a refusal from a fault.

## Change log

- `2026-12-06T18:38:48.820140+00:00` — opened
- `2026-12-06T18:38:50.718986+00:00` — resolved (final_answer="New StepError::Denied(String).")
