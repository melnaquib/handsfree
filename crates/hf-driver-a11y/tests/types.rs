//! The action-side types are usable from outside the crate.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_driver_a11y::{
    Action, ActionError, ActionKind, ActionResult, Answer, Approver, AuditRecord, AuditSink,
    MemoryAudit, NoApprover, Outcome, Policy, Request, Rule, Verified, APPROVAL_TIMEOUT,
};

#[test]
fn public_api_is_reachable() {
    let p = Policy::default().with(ActionKind::Focus, Rule::Allow);
    assert_eq!(p.rule(ActionKind::Focus), Rule::Allow);
    assert_eq!(p.rule(ActionKind::Type), Rule::Ask);

    let a = Action::Open { target: "x".into() };
    assert_eq!(a.kind(), ActionKind::Open);

    let r = ActionResult::dispatched(Verified::NotApplicable);
    assert!(r.dispatched);

    let req = Request {
        kind: ActionKind::Approve,
        message: "m".into(),
    };
    assert_eq!(NoApprover.ask(&req, APPROVAL_TIMEOUT), Answer::Deny);

    let audit = MemoryAudit::default();
    audit.record(AuditRecord {
        run_id: "r".into(),
        kind: ActionKind::Open,
        target: None,
        outcome: Outcome::Refused("x".into()),
        approval: None,
        text_len: None,
    });
    assert_eq!(audit.records().len(), 1);
    assert_eq!(ActionError::Denied.to_string(), "denied by policy");
}
