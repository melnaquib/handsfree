# Decision Moment `01M96ABN3BC8QK37CNC34MHNEQ`

- **Mission:** `highlight-overlay-01M96A92`
- **Origin flow:** `specify`
- **Slot key:** `specify.wayland-rule`
- **Input key:** `wayland-rule`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:37:45.963566+00:00`
- **Resolved:** `2026-12-06T18:37:47.808658+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What counts as unsupported on Linux?

## Options

_(none)_

## Final answer

XDG_SESSION_TYPE=wayland or non-empty WAYLAND_DISPLAY (even with XWayland DISPLAY); no DISPLAY and no WAYLAND_DISPLAY is also an error

## Rationale

XWayland would draw a wrong window (no always-on-top, mismatched coordinates).

## Change log

- `2026-12-06T18:37:45.963566+00:00` — opened
- `2026-12-06T18:37:47.808658+00:00` — resolved (final_answer="XDG_SESSION_TYPE=wayland or non-empty WAYLAND_DISPLAY (even with XWayland DISPLAY); no DISPLAY and no WAYLAND_DISPLAY is also an error")
