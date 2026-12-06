# Decision Moment `01M96ABCHV3A8NMF8K1NC3C8RZ`

- **Mission:** `approval-settings-01M96A8W`
- **Origin flow:** `specify`
- **Slot key:** `specify.enum_location`
- **Input key:** `enum_location`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:37:37.211036+00:00`
- **Resolved:** `2026-12-06T18:37:38.989793+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where does the sequence approval mode enum for settings live (hf-config cannot depend on hf-driver, which depends on hf-config)?

## Options

_(none)_

## Final answer

A small SequenceApproval enum in hf-config with the same four variants and snake_case names; From<SequenceApproval> for ApprovalMode in hf-driver; a test keeps them in step.

## Rationale

Avoids a dependency cycle and moving ApprovalMode (used widely); recommended default.

## Change log

- `2026-12-06T18:37:37.211036+00:00` — opened
- `2026-12-06T18:37:38.989793+00:00` — resolved (final_answer="A small SequenceApproval enum in hf-config with the same four variants and snake_case names; From<SequenceApproval> for ApprovalMode in hf-driver; a test keeps them in step.")
