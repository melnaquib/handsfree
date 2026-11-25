//! Actions through the one enforcement path, against xa11y's mock tree with a write-through
//! overlay (see `common`). Ids come from the read driver, as a caller gets them.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::Overlay;
use hf_driver_a11y::{
    A11yDriver, Action, ActionError, ActionKind, Answer, AuditSink, Fields, FocusTarget, Limits,
    MemoryAudit, NoApprover, NodeId, Outcome, Policy, Rule, ScriptedApprover, Verified, WindowId,
};

struct Desk {
    prov: Arc<Overlay>,
    drv: A11yDriver,
    audit: Arc<MemoryAudit>,
    win: WindowId,
    win2: WindowId,
    button: NodeId,
    label: NodeId,
    field: NodeId,
}

fn allow_all() -> Policy {
    ActionKind::ALL
        .iter()
        .fold(Policy::default(), |p, k| p.with(*k, Rule::Allow))
}

struct SharedAudit(Arc<MemoryAudit>);
impl AuditSink for SharedAudit {
    fn record(&self, r: hf_driver_a11y::AuditRecord) {
        self.0.record(r);
    }
}

struct SharedApprover(Arc<ScriptedApprover>);
impl hf_driver_a11y::Approver for SharedApprover {
    fn ask(&self, r: &hf_driver_a11y::Request, t: std::time::Duration) -> Answer {
        self.0.ask(r, t)
    }
}

fn node(drv: &A11yDriver, win: &WindowId, selector: &str) -> NodeId {
    let found = drv
        .list_window_nodes(
            std::slice::from_ref(win),
            &Limits::default(),
            &Fields::compact(),
            Some(selector),
        )
        .unwrap();
    assert_eq!(found.nodes.len(), 1, "{selector}");
    found.nodes[0].id.clone()
}

/// `secret`: the "Search" field is reported as a password field.
fn desk_with(policy: Policy, approver: Box<dyn hf_driver_a11y::Approver>, secret: bool) -> Desk {
    let prov = Overlay::new(xa11y::mock::build_split_provider());
    if secret {
        prov.mark_password("Search");
    }
    let audit = Arc::new(MemoryAudit::default());
    let drv = A11yDriver::acting(
        prov.clone(),
        policy,
        approver,
        Box::new(SharedAudit(Arc::clone(&audit))),
        "run-1",
    );
    let wins = drv.list_windows().unwrap();
    let by_title = |t: &str| wins.iter().find(|w| w.title == t).unwrap().id.clone();
    let win = by_title("Main Window");
    let win2 = by_title("Second Window");
    let button = node(&drv, &win, r#"button[name="Back"]"#);
    let label = node(&drv, &win, r#"[name="Status"]"#);
    let field = node(&drv, &win, r#"text_field[name="Search"]"#);
    Desk {
        prov,
        drv,
        audit,
        win,
        win2,
        button,
        label,
        field,
    }
}

fn desk(policy: Policy, approver: Box<dyn hf_driver_a11y::Approver>) -> Desk {
    desk_with(policy, approver, false)
}

fn set_value(d: &Desk, v: &str) -> Action {
    Action::SetValue {
        node: d.field.clone(),
        value: v.into(),
        expect_window: None,
    }
}

#[test]
fn focus_window_is_verified_by_readback() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let r = d
        .drv
        .execute(Action::Focus {
            target: FocusTarget::Window(d.win2.clone()),
            expect_window: None,
        })
        .unwrap();
    assert!(r.dispatched);
    assert_eq!(r.verified, Verified::True);
    assert_eq!(d.prov.calls().len(), 1);
}

#[test]
fn focus_that_did_not_take_is_false() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.set_ignore_writes(true);
    for target in [
        FocusTarget::Window(d.win2.clone()),
        FocusTarget::Node(d.field.clone()),
    ] {
        let r = d
            .drv
            .execute(Action::Focus {
                target,
                expect_window: None,
            })
            .unwrap();
        assert!(r.dispatched);
        assert_eq!(r.verified, Verified::False);
    }
}

#[test]
fn focus_node_is_verified_by_readback() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let r = d
        .drv
        .execute(Action::Focus {
            target: FocusTarget::Node(d.field.clone()),
            expect_window: Some(d.win.clone()),
        })
        .unwrap();
    assert_eq!(r.verified, Verified::True);
}

#[test]
fn click_uses_the_accessibility_action_and_refuses_without_one() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let r = d
        .drv
        .execute(Action::Click {
            node: d.button.clone(),
            expect_window: None,
        })
        .unwrap();
    assert!(r.dispatched);
    let calls = d.prov.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1, "press");
    let e = d
        .drv
        .execute(Action::Click {
            node: d.label.clone(),
            expect_window: None,
        })
        .unwrap_err();
    assert!(matches!(e, ActionError::Refused(_)), "{e:?}");
    assert_eq!(d.prov.calls().len(), 1);
}

#[test]
fn invoke_a_named_action() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let r = d
        .drv
        .execute(Action::Invoke {
            node: d.button.clone(),
            name: "press".into(),
            expect_window: None,
        })
        .unwrap();
    assert_eq!(r.verified, Verified::Unverifiable);
    assert_eq!(d.prov.calls()[0].1, "press");
}

#[test]
fn set_value_is_read_back() {
    let d = desk(allow_all(), Box::new(NoApprover));
    assert_eq!(
        d.drv.execute(set_value(&d, "abc")).unwrap().verified,
        Verified::True
    );
    d.prov.set_ignore_writes(true);
    assert_eq!(
        d.drv.execute(set_value(&d, "xyz")).unwrap().verified,
        Verified::False
    );
}

#[test]
fn set_value_on_a_node_that_reports_no_value_is_unverifiable_not_false() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.set_ignore_writes(true);
    let r = d
        .drv
        .execute(Action::SetValue {
            node: d.button.clone(),
            value: "x".into(),
            expect_window: None,
        })
        .unwrap();
    assert!(r.dispatched);
    assert_eq!(r.verified, Verified::Unverifiable);
}

#[test]
fn password_needs_approval_even_when_policy_allows_and_is_never_echoed() {
    let approver = Arc::new(ScriptedApprover::new([Answer::Grant]));
    let d = desk_with(
        allow_all(),
        Box::new(SharedApprover(Arc::clone(&approver))),
        true,
    );
    let r = d
        .drv
        .execute(Action::Type {
            node: Some(d.field.clone()),
            text: "hunter2".into(),
            expect_window: None,
        })
        .unwrap();
    assert_eq!(r.verified, Verified::Unverifiable);
    assert!(!format!("{r:?}").contains("hunter2"));
    let asked = approver.asked();
    assert_eq!(asked.len(), 1);
    assert!(!asked[0].message.contains("hunter2"));
    let recs = d.audit.records();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].text_len, Some(7));
    assert_eq!(recs[0].approval, Some(Answer::Grant));
    assert!(!format!("{recs:?}").contains("hunter2"));
}

#[test]
fn password_without_a_grant_sends_nothing() {
    let d = desk_with(allow_all(), Box::new(NoApprover), true);
    let e = d.drv.execute(set_value(&d, "x")).unwrap_err();
    assert_eq!(e, ActionError::NeedsApproval);
    assert!(d.prov.calls().is_empty());
}

#[test]
fn typing_appends_and_verifies_and_caps_length() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let typ = |text: String| Action::Type {
        node: Some(d.field.clone()),
        text,
        expect_window: None,
    };
    let r = d.drv.execute(typ("hi".into())).unwrap();
    assert_eq!(r.verified, Verified::True);
    let before = d.prov.calls().len();
    let e = d.drv.execute(typ("a".repeat(4097))).unwrap_err();
    assert!(matches!(e, ActionError::Refused(_)));
    assert_eq!(d.prov.calls().len(), before);
}

#[test]
fn typing_that_did_not_take_is_false() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.set_ignore_writes(true);
    let r = d
        .drv
        .execute(Action::Type {
            node: Some(d.field.clone()),
            text: "hi".into(),
            expect_window: None,
        })
        .unwrap();
    assert!(r.dispatched);
    assert_eq!(r.verified, Verified::False);
}

#[test]
fn typing_into_the_focused_field_needs_verified_focus() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let typ = || Action::Type {
        node: None,
        text: "ok".into(),
        expect_window: Some(d.win.clone()),
    };
    // No focused field: nothing is sent.
    assert!(matches!(
        d.drv.execute(typ()).unwrap_err(),
        ActionError::Unverified(_)
    ));
    assert!(d.prov.calls().is_empty());
    // Focus the field, then type.
    d.drv
        .execute(Action::Focus {
            target: FocusTarget::Node(d.field.clone()),
            expect_window: None,
        })
        .unwrap();
    let before = d.prov.calls().len();
    assert_eq!(d.drv.execute(typ()).unwrap().verified, Verified::True);
    assert_eq!(d.prov.calls().len(), before + 1);
    // The focused field is in the main window, not the second one.
    let e = d
        .drv
        .execute(Action::Type {
            node: None,
            text: "no".into(),
            expect_window: Some(d.win2.clone()),
        })
        .unwrap_err();
    assert!(matches!(e, ActionError::Foreign(_)), "{e:?}");
    assert_eq!(d.prov.calls().len(), before + 1);
}

/// Every action this build implements, for the safety matrix.
fn actions(d: &Desk) -> Vec<Action> {
    let w = Some(d.win.clone());
    vec![
        Action::Focus {
            target: FocusTarget::Node(d.field.clone()),
            expect_window: w.clone(),
        },
        Action::Invoke {
            node: d.button.clone(),
            name: "press".into(),
            expect_window: w.clone(),
        },
        Action::Click {
            node: d.button.clone(),
            expect_window: w.clone(),
        },
        Action::SetValue {
            node: d.field.clone(),
            value: "v".into(),
            expect_window: w.clone(),
        },
        Action::Type {
            node: Some(d.field.clone()),
            text: "t".into(),
            expect_window: w,
        },
    ]
}

#[test]
fn stale_ids_send_nothing() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let acts = actions(&d);
    d.drv.list_windows().unwrap(); // new generation: every id above is stale
    for a in acts {
        let e = d.drv.execute(a).unwrap_err();
        assert!(matches!(e, ActionError::Stale(_)), "{e:?}");
    }
    assert!(d.prov.calls().is_empty());
    assert_eq!(d.audit.records().len(), 5);
}

#[test]
fn unknown_ids_send_nothing() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let gen = d.drv.generation();
    let e = d
        .drv
        .execute(Action::Click {
            node: NodeId::new(gen, "n999"),
            expect_window: None,
        })
        .unwrap_err();
    assert!(matches!(e, ActionError::A11y(_)), "{e:?}");
    assert!(d.prov.calls().is_empty());
}

#[test]
fn foreign_ids_send_nothing() {
    let d = desk(allow_all(), Box::new(NoApprover));
    // The node lives in the main window but the caller says it expects the second one.
    for a in [
        Action::Click {
            node: d.button.clone(),
            expect_window: Some(d.win2.clone()),
        },
        Action::Invoke {
            node: d.button.clone(),
            name: "press".into(),
            expect_window: Some(d.win2.clone()),
        },
    ] {
        let e = d.drv.execute(a).unwrap_err();
        assert!(matches!(e, ActionError::Foreign(_)), "{e:?}");
    }
    assert!(d.prov.calls().is_empty());
}

#[test]
fn default_policy_asks_and_a_silent_or_denying_approver_sends_nothing() {
    for approver in [
        Box::new(NoApprover) as Box<dyn hf_driver_a11y::Approver>,
        Box::new(ScriptedApprover::new([Answer::Deny; 5])),
        Box::new(ScriptedApprover::new([Answer::TimedOut; 5])),
    ] {
        let d = desk(Policy::default(), approver);
        for a in actions(&d) {
            let e = d.drv.execute(a).unwrap_err();
            assert!(
                matches!(e, ActionError::NeedsApproval | ActionError::TimedOut),
                "{e:?}"
            );
        }
        assert!(d.prov.calls().is_empty());
        assert_eq!(d.audit.records().len(), 5);
    }
}

#[test]
fn deny_rule_wins_and_allow_rule_skips_the_approver() {
    let approver = Arc::new(ScriptedApprover::new([]));
    let d = desk(
        allow_all().with(ActionKind::Click, Rule::Deny),
        Box::new(SharedApprover(Arc::clone(&approver))),
    );
    let e = d
        .drv
        .execute(Action::Click {
            node: d.button.clone(),
            expect_window: None,
        })
        .unwrap_err();
    assert_eq!(e, ActionError::Denied);
    d.drv
        .execute(Action::Invoke {
            node: d.button.clone(),
            name: "press".into(),
            expect_window: None,
        })
        .unwrap();
    assert!(approver.asked().is_empty());
}

#[test]
fn every_action_writes_one_audit_record_with_run_id() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.drv
        .execute(Action::Click {
            node: d.button.clone(),
            expect_window: None,
        })
        .unwrap();
    let recs = d.audit.records();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].run_id, "run-1");
    assert_eq!(recs[0].kind, ActionKind::Click);
    assert_eq!(recs[0].outcome, Outcome::Executed);
}

#[test]
fn reading_never_calls_a_mutating_provider_method() {
    // The provider's mutating methods are crate-private to the enforcement path: listing,
    // searching and reading nodes leave the overlay's call log empty.
    let d = desk(allow_all(), Box::new(NoApprover));
    // Read the nodes first: a new listing would make the desk's ids stale.
    for r in d
        .drv
        .node_infos(&[d.button.clone(), d.field.clone()], &Fields::all(), true)
    {
        r.unwrap();
    }
    assert_eq!(d.drv.list_windows().unwrap().len(), 2);
    assert!(d.prov.calls().is_empty());
}

#[test]
fn a_failed_read_back_after_sending_is_unverified_not_a_refusal() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.vanish_after_write(true);
    let r = d
        .drv
        .execute(Action::Type {
            node: Some(d.field.clone()),
            text: "once".into(),
            expect_window: None,
        })
        .unwrap();
    assert!(r.dispatched);
    assert_eq!(r.verified, Verified::Unverifiable);
    let recs = d.audit.records();
    assert_eq!(recs[0].outcome, Outcome::Executed);
    // The text went out exactly once.
    assert_eq!(d.prov.calls().len(), 1);
}

#[test]
fn a_field_that_became_a_password_after_its_id_was_issued_still_asks() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.mark_password("Search");
    let e = d.drv.execute(set_value(&d, "x")).unwrap_err();
    assert_eq!(e, ActionError::NeedsApproval);
    assert!(d.prov.calls().is_empty());
}

#[test]
fn the_approval_names_the_element_it_acts_on() {
    let approver = Arc::new(ScriptedApprover::new([Answer::Grant]));
    let d = desk(
        Policy::default(),
        Box::new(SharedApprover(Arc::clone(&approver))),
    );
    d.drv
        .execute(Action::Click {
            node: d.button.clone(),
            expect_window: None,
        })
        .unwrap();
    let asked = approver.asked();
    assert!(asked[0].message.contains("Back"), "{:?}", asked[0]);
}

fn close(window: &WindowId) -> Action {
    Action::CloseWindow {
        window: window.clone(),
    }
}

#[test]
fn close_window_presses_the_windows_close_button() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.add_close_button("Second Window");
    let r = d.drv.execute(close(&d.win2)).unwrap();
    assert!(r.dispatched);
    assert_eq!(r.verified, Verified::Unverifiable);
    assert!(r.reason.unwrap().contains("Close button"));
    assert_eq!(d.prov.calls(), [(9000, "press".to_string())]);
}

#[test]
fn close_window_without_a_close_button_asks_the_platform() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let r = d.drv.execute(close(&d.win)).unwrap();
    assert!(r.dispatched);
    assert_eq!(r.verified, Verified::Unverifiable);
    assert!(r.reason.unwrap().contains("asked the platform"));
    assert!(d.prov.calls().iter().any(|(_, a)| a == "close"));
}

#[test]
fn close_window_that_the_platform_cannot_close_says_so() {
    let d = desk(allow_all(), Box::new(NoApprover));
    d.prov.close_unsupported(true);
    let e = d.drv.execute(close(&d.win2)).unwrap_err();
    assert!(matches!(e, ActionError::Unsupported(_)), "{e:?}");
}

#[test]
fn close_window_asks_by_default_and_names_the_window() {
    let approver = Arc::new(ScriptedApprover::new([Answer::Deny]));
    let d = desk(
        Policy::default(),
        Box::new(SharedApprover(Arc::clone(&approver))),
    );
    let e = d.drv.execute(close(&d.win)).unwrap_err();
    assert_eq!(e, ActionError::NeedsApproval);
    assert!(d.prov.calls().is_empty());
    let asked = approver.asked();
    assert!(asked[0].message.contains("Main Window"), "{:?}", asked[0]);
    let recs = d.audit.records();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].kind, ActionKind::CloseWindow);
    assert_eq!(recs[0].target.as_deref(), Some(d.win.to_string().as_str()));
}

#[test]
fn close_window_refuses_an_id_that_is_not_a_window() {
    let d = desk(allow_all(), Box::new(NoApprover));
    let not_a_window = WindowId::new(d.button.generation, d.button.handle.clone());
    let e = d.drv.execute(close(&not_a_window)).unwrap_err();
    assert!(matches!(e, ActionError::Refused(_)), "{e:?}");
    assert!(d.prov.calls().is_empty());
}
