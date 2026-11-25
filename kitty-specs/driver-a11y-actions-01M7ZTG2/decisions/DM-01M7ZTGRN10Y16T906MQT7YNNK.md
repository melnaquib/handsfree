# Decision Moment `01M7ZTGRN10Y16T906MQT7YNNK`

- **Mission:** `driver-a11y-actions-01M7ZTG2`
- **Origin flow:** `specify`
- **Slot key:** `specify.scope.approval-timeout`
- **Input key:** `approval_timeout`
- **Status:** `resolved`
- **Created:** `2026-11-21T19:49:47.809194+00:00`
- **Resolved:** `2026-11-25T14:48:40.169363+00:00`
- **Opened by:** `cli`
- **Other answer:** `false`

## Question

How long does an approval request wait for the human before it counts as denied?

## Options

- 120 seconds then denied
- No timeout
- Other

## Final answer

Keep 120 s as the default; configurable in settings (Policy::with_approval_timeout).

## Rationale

_(none)_

## Change log

- `2026-11-21T19:49:47.809194+00:00` — opened
- `2026-11-25T14:48:40.169363+00:00` — resolved (final_answer="Keep 120 s as the default; configurable in settings (Policy::with_approval_timeout).")
