# Decision Moment `01M96AB259PTRMQRE16FRH1HDB`

- **Mission:** `gnome-highlight-overlay-01M96A8K`
- **Origin flow:** `specify`
- **Slot key:** `specify.location`
- **Input key:** `location`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:37:26.569730+00:00`
- **Resolved:** `2026-12-06T18:37:28.436443+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where does the code live?

## Options

_(none)_

## Final answer

A highlight module and a doctor module in the handsfree crate; extension files under crates/handsfree/extension/

## Rationale

A new crate needs owner approval; the binary embeds the files with include_str! relative to the crate so packaging works

## Change log

- `2026-12-06T18:37:26.569730+00:00` — opened
- `2026-12-06T18:37:28.436443+00:00` — resolved (final_answer="A highlight module and a doctor module in the handsfree crate; extension files under crates/handsfree/extension/")
