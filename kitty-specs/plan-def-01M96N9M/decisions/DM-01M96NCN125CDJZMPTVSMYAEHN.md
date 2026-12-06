# Decision Moment `01M96NCN125CDJZMPTVSMYAEHN`

- **Mission:** `plan-def-01M96N9M`
- **Origin flow:** `specify`
- **Slot key:** `specify.expr_serialize`
- **Input key:** `expr_serialize`
- **Status:** `resolved`
- **Created:** `2026-12-06T21:50:32.995017+00:00`
- **Resolved:** `2026-12-06T21:50:34.649238+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Expr only derives Deserialize; how do PlanDef round-trips work?

## Options

_(none)_

## Final answer

Add Serialize to hf_core::Expr (one derive, no behaviour change).

## Rationale

The brief says reuse hf_core::Expr; round-trip needs Serialize; smallest change.

## Change log

- `2026-12-06T21:50:32.995017+00:00` — opened
- `2026-12-06T21:50:34.649238+00:00` — resolved (final_answer="Add Serialize to hf_core::Expr (one derive, no behaviour change).")
