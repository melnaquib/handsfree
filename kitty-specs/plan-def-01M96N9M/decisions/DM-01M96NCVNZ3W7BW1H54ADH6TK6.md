# Decision Moment `01M96NCVNZ3W7BW1H54ADH6TK6`

- **Mission:** `plan-def-01M96N9M`
- **Origin flow:** `specify`
- **Slot key:** `specify.branch_ids`
- **Input key:** `branch_ids`
- **Status:** `resolved`
- **Created:** `2026-12-06T21:50:39.807341+00:00`
- **Resolved:** `2026-12-06T21:50:42.059094+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How are ids numbered inside a branch?

## Options

_(none)_

## Final answer

then nodes first, else nodes after them, one run of children 1..n under the branch id.

## Rationale

No extra id level that names no node; stays outline style.

## Change log

- `2026-12-06T21:50:39.807341+00:00` — opened
- `2026-12-06T21:50:42.059094+00:00` — resolved (final_answer="then nodes first, else nodes after them, one run of children 1..n under the branch id.")
