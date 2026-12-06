# Decision Moment `01M96AATYHAPHD8XC1JD1V0B15`

- **Mission:** `gnome-highlight-overlay-01M96A8K`
- **Origin flow:** `specify`
- **Slot key:** `specify.transport`
- **Input key:** `transport`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:37:19.185784+00:00`
- **Resolved:** `2026-12-06T18:37:20.976616+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How does handsfree call the D-Bus interface, given zbus is not approved?

## Options

_(none)_

## Final answer

Call gdbus (GLib) as a subprocess behind a Highlighter trait; zbus swap listed as an owner decision

## Rationale

zbus is a new dependency needing owner approval (CONTRIBUTING rule 8); gdbus ships with GNOME

## Change log

- `2026-12-06T18:37:19.185784+00:00` — opened
- `2026-12-06T18:37:20.976616+00:00` — resolved (final_answer="Call gdbus (GLib) as a subprocess behind a Highlighter trait; zbus swap listed as an owner decision")
