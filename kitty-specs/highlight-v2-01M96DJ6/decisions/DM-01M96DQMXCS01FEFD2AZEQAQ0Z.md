# Decision Moment `01M96DQMXCS01FEFD2AZEQAQ0Z`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `specify`
- **Slot key:** `specify.duration-owner`
- **Input key:** `duration-owner`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:44.716345+00:00`
- **Resolved:** `2026-12-06T19:36:46.448348+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Who hides the items after the duration, given Show has no duration argument?

## Options

_(none)_

## Final answer

The backend: the zbus client spawns a Hide timer (newer call cancels the older); the egui overlay keeps its own deadline. The extension has no timer.

## Rationale

Keeps the signature; timing is a client concern; works with one code path per backend.

## Change log

- `2026-12-06T19:36:44.716345+00:00` — opened
- `2026-12-06T19:36:46.448348+00:00` — resolved (final_answer="The backend: the zbus client spawns a Hide timer (newer call cancels the older); the egui overlay keeps its own deadline. The extension has no timer.")
