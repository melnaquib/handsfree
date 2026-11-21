# Data model

- `Action`: `Focus{target}`, `Invoke{node, name}`, `SetValue{node, value}`, `Click{node}`, `Type{node: Option, text}`, `Launch{program, args}`, `Open{target}`, `Approve{message}`, `Handoff{message}`, `Checkpoint{message}`. Each may carry `expect_window: Option<WindowId>`.
- `ActionResult { dispatched: bool, verified: Verified, reason: Option<String>, pid: Option<u32> }`; `Verified = True | False | Unverifiable | NotApplicable`.
- `Policy`: map from `ActionKind` to `Rule = Allow | Ask | Deny`; default for every kind is `Ask`; password typing and launch are `Ask` and cannot be set to `Allow` by the model (policy is built by the host).
- `Request { kind, message }`, `Answer = Grant | Deny | TimedOut`.
- `AuditRecord { run_id, kind, target: Option<String>, outcome, approval: Option<Answer>, text_len: Option<usize> }`.
- Errors: `A11yError` (existing) plus `ActionError { Denied, NeedsApproval, TimedOut, Stale, Foreign, Unverified(focus), Refused(reason), Unsupported }`.
