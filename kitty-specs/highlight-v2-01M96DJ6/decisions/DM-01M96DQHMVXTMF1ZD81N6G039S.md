# Decision Moment `01M96DQHMVXTMF1ZD81N6G039S`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `specify`
- **Slot key:** `specify.style-method`
- **Input key:** `style-method`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:41.371859+00:00`
- **Resolved:** `2026-12-06T19:36:43.044573+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How does the client pass colours and thickness to the GNOME extension when the owner fixed only Show(a((iiii)ss))?

## Options

_(none)_

## Final answer

Add a second D-Bus method SetStyle(ssiss) called before each Show; Show keeps the owner's signature.

## Rationale

Settings live on the client; the extension cannot read them. Putting style in Show would change the owner's signature.

## Change log

- `2026-12-06T19:36:41.371859+00:00` — opened
- `2026-12-06T19:36:43.044573+00:00` — resolved (final_answer="Add a second D-Bus method SetStyle(ssiss) called before each Show; Show keeps the owner's signature.")
