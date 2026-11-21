# Research: Approval dialog

- R1 Standard library channels are enough; no new dependency.
- R2 Separating `ApprovalRequester` (ask) from `ApprovalInbox` (answer) enforces 'only the human can grant' by construction.
