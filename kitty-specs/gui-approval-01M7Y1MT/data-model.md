# Data model

- `ApprovalKind { Approve, Handoff, Checkpoint }`
- `ApprovalRequest { id, kind, message }`
- `Decision { Approved, Denied }`
- `ApprovalRequester::request(kind, message) -> ApprovalTicket` (Clone, Send)
- `ApprovalInbox::{poll, current, decide}` (GUI only, not Clone)
- `ApprovalTicket::{wait, wait_timeout, try_decision}`; any failure is Denied
