# Decision Moment `01M96DR240M5B7RHEYEGEF0QRM`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `plan`
- **Slot key:** `plan.cli-kept`
- **Input key:** `cli-kept`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:58.240636+00:00`
- **Resolved:** `2026-12-06T19:36:59.885020+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Keep the 'handsfree highlight' CLI?

## Options

_(none)_

## Final answer

Keep it with optional --title and --descr; it uses Overlay, so it reaches the GNOME extension; on other desktops it reports that the egui overlay lives in the tray app. The tray gets a 'Highlight test' entry for X11.

## Rationale

The CLI is the only way to try the GNOME path from a shell; a separate process cannot reach the tray's in-process overlay.

## Change log

- `2026-12-06T19:36:58.240636+00:00` — opened
- `2026-12-06T19:36:59.885020+00:00` — resolved (final_answer="Keep it with optional --title and --descr; it uses Overlay, so it reaches the GNOME extension; on other desktops it reports that the egui overlay lives in the tray app. The tray gets a 'Highlight test' entry for X11.")
