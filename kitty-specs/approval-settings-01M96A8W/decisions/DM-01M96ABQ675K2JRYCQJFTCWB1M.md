# Decision Moment `01M96ABQ675K2JRYCQJFTCWB1M`

- **Mission:** `approval-settings-01M96A8W`
- **Origin flow:** `specify`
- **Slot key:** `specify.host_handover`
- **Input key:** `host_handover`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:37:48.103429+00:00`
- **Resolved:** `2026-12-06T18:37:49.839870+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How does the host hand the settings to the a11y driver without a new dependency?

## Options

_(none)_

## Final answer

A11yDriver::with_approval(impl Into<ApprovalMode>, Duration); RunConfig gets sequence_approval and approval_timeout fields and an a11y_driver() builder; no new crate edge.

## Rationale

hf-driver already depends on hf-config, so the From impl lives there; handsfree already depends on hf-driver-a11y.

## Change log

- `2026-12-06T18:37:48.103429+00:00` — opened
- `2026-12-06T18:37:49.839870+00:00` — resolved (final_answer="A11yDriver::with_approval(impl Into<ApprovalMode>, Duration); RunConfig gets sequence_approval and approval_timeout fields and an a11y_driver() builder; no new crate edge.")
