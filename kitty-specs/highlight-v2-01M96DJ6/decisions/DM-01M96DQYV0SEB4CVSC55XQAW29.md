# Decision Moment `01M96DQYV0SEB4CVSC55XQAW29`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `plan`
- **Slot key:** `plan.overlay-thread`
- **Input key:** `overlay-thread`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:54.880317+00:00`
- **Resolved:** `2026-12-06T19:36:56.516302+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How does the egui overlay run inside a tray whose main thread is the GTK loop?

## Options

_(none)_

## Final answer

A thread of its own running eframe::run_native with winit's with_any_thread(true) (X11), one persistent hidden-when-idle window; winit is added as a direct dependency (0.30, already in Cargo.lock, x11 feature only).

## Rationale

A winit event loop cannot be created twice per process, so a persistent window is required; GTK keeps the main thread. The alternative (egui on main, GTK in a thread) avoids winit but changes Quit handling and the tray for Wayland sessions.

## Change log

- `2026-12-06T19:36:54.880317+00:00` — opened
- `2026-12-06T19:36:56.516302+00:00` — resolved (final_answer="A thread of its own running eframe::run_native with winit's with_any_thread(true) (X11), one persistent hidden-when-idle window; winit is added as a direct dependency (0.30, already in Cargo.lock, x11 feature only).")
