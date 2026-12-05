# Decision Moment `01M934RXWS6KWTS7Z0Q45YS6DP`

- **Mission:** `clipboard-steps-01M934PS`
- **Origin flow:** `specify`
- **Slot key:** `home_crate`
- **Input key:** `home_crate`
- **Status:** `resolved`
- **Created:** `2026-12-05T13:02:26.201533+00:00`
- **Resolved:** `2026-12-05T13:02:53.808418+00:00`
- **Opened by:** `claude`
- **Other answer:** `false`

## Question

Where do the clipboard steps live?

## Options

- a11y driver
- hf-gui
- new crate

## Final answer

a11y driver (hf-driver-a11y)

## Rationale

Default; no doc says otherwise. Platform-specific code stays behind the arboard crate; a wrapper crate would need owner approval.

## Change log

- `2026-12-05T13:02:26.201533+00:00` — opened
- `2026-12-05T13:02:53.808418+00:00` — resolved (final_answer="a11y driver (hf-driver-a11y)")
