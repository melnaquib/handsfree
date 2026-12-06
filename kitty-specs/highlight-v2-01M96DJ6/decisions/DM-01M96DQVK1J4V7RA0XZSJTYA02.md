# Decision Moment `01M96DQVK1J4V7RA0XZSJTYA02`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `specify`
- **Slot key:** `specify.empty-items`
- **Input key:** `empty-items`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:51.553476+00:00`
- **Resolved:** `2026-12-06T19:36:53.215623+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What does a call with an empty items array do?

## Options

_(none)_

## Final answer

It is refused with HighlightError::NoItems; use hide to clear. More than 100 items is refused too; text is cut at 200 characters (title) and 500 (descr).

## Rationale

An empty show that silently hides is a surprising overload; explicit hide exists.

## Change log

- `2026-12-06T19:36:51.553476+00:00` — opened
- `2026-12-06T19:36:53.215623+00:00` — resolved (final_answer="It is refused with HighlightError::NoItems; use hide to clear. More than 100 items is refused too; text is cut at 200 characters (title) and 500 (descr).")
