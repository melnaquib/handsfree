# Decision Moment `01M96DR5CZG66S9E9CWMQ99TA5`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `plan`
- **Slot key:** `plan.zbus-features`
- **Input key:** `zbus-features`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:37:01.599074+00:00`
- **Resolved:** `2026-12-06T19:37:03.288849+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Which zbus features?

## Options

_(none)_

## Final answer

zbus 5 (lock has 5.19.0), default-features=false with async-io and blocking-api, the same set already compiled for atspi and egui; blocking API; 2 second method timeout.

## Rationale

No new crates beyond the lock; blocking API fits a synchronous Overlay.

## Change log

- `2026-12-06T19:37:01.599074+00:00` — opened
- `2026-12-06T19:37:03.288849+00:00` — resolved (final_answer="zbus 5 (lock has 5.19.0), default-features=false with async-io and blocking-api, the same set already compiled for atspi and egui; blocking API; 2 second method timeout.")
