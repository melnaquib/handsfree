//! The driver's ops as a plan runner would use them: found by name in the read or act map, given
//! a target id and JSON arguments, with ids issued by the discovery calls.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::Overlay;
use hf_driver::{
    run_sequence, ApprovalMode, Driver, DriverRunContext, OpError, OpKind, OpResult, Step,
};
use hf_driver_a11y::{
    A11yDriver, ActionError, ActionKind, Answer, MemoryAudit, Policy, Rule, ScriptedApprover,
};
use serde_json::{json, Value};

struct Desk {
    prov: Arc<Overlay>,
    drv: A11yDriver,
    ctx: DriverRunContext<A11yDriver>,
    audit: Arc<MemoryAudit>,
}

struct Audit(Arc<MemoryAudit>);
impl hf_driver_a11y::AuditSink for Audit {
    fn record(&self, r: hf_driver_a11y::AuditRecord) {
        self.0.record(r);
    }
}

fn desk(policy: Policy, answers: Vec<Answer>) -> Desk {
    let prov = Overlay::new(xa11y::mock::build_split_provider());
    let audit = Arc::new(MemoryAudit::default());
    let drv = A11yDriver::acting(
        prov.clone(),
        policy,
        Box::new(ScriptedApprover::new(answers)),
        Box::new(Audit(Arc::clone(&audit))),
        "ops-1",
    );
    let ctx = drv.start_run();
    Desk {
        prov,
        drv,
        ctx,
        audit,
    }
}

fn call(d: &Desk, name: &str, target: Option<&str>, args: Value) -> OpResult {
    let (_, op) = d
        .drv
        .ops()
        .find(name)
        .ok_or_else(|| OpError::UnknownOp(name.into()))?;
    op(target, args, Some(&d.ctx))
}

fn window_id(d: &Desk, title: &str) -> String {
    let wins = Driver::list_windows(&d.drv, &d.ctx, Value::Null).unwrap();
    let w = wins
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["title"] == title)
        .unwrap();
    w["id"].as_str().unwrap().to_string()
}

fn node_id(d: &Desk, win: &str, selector: &str) -> String {
    let found = d
        .drv
        .search(&d.ctx, selector, json!({ "windows": [win] }))
        .unwrap();
    assert_eq!(found["nodes"].as_array().unwrap().len(), 1, "{selector}");
    found["nodes"][0]["id"].as_str().unwrap().to_string()
}

fn failed_with(e: OpError) -> ActionError {
    match e {
        OpError::Failed(inner) => inner.downcast_ref::<ActionError>().cloned().unwrap(),
        other => panic!("not a driver error: {other:?}"),
    }
}

fn allow_all() -> Policy {
    ActionKind::ALL
        .iter()
        .fold(Policy::default(), |p, k| p.with(*k, Rule::Allow))
}

#[test]
fn caps_list_the_registered_ops_and_declare_discovery() {
    let d = desk(Policy::default(), vec![]);
    let caps = d.drv.driver_caps();
    assert_eq!(caps.read_ops, ["node_info", "tree", "window_info"]);
    assert!(caps.act_ops.contains(&"click") && caps.act_ops.contains(&"launch"));
    assert!(caps.discovery.list_windows && caps.discovery.search);
    assert!(caps.description.contains("xa11y"));
}

#[test]
fn a_name_that_is_not_an_op_is_unknown() {
    let d = desk(Policy::default(), vec![]);
    assert!(d.drv.ops().find("no_such_op").is_none());
    assert!(matches!(
        call(&d, "no_such_op", None, Value::Null),
        Err(OpError::UnknownOp(_))
    ));
    // Read ops are found as reads, act ops as acts.
    assert_eq!(d.drv.ops().find("tree").unwrap().0, OpKind::Read);
    assert_eq!(d.drv.ops().find("click").unwrap().0, OpKind::Act);
}

#[test]
fn discovery_issues_ids_the_read_ops_accept() {
    let d = desk(Policy::default(), vec![]);
    let win = window_id(&d, "Main Window");
    let info = call(&d, "window_info", Some(&win), Value::Null).unwrap();
    assert_eq!(info["title"], "Main Window");
    let button = node_id(&d, &win, r#"button[name="Back"]"#);
    let node = call(
        &d,
        "node_info",
        Some(&button),
        json!({ "fields": ["name", "role"] }),
    )
    .unwrap();
    assert_eq!(node["name"], "Back");
    assert_eq!(node["role"], "button");
    let tree = call(&d, "tree", Some(&win), json!({ "depth": 2 })).unwrap();
    assert!(!tree["nodes"].as_array().unwrap().is_empty());
    assert!(d.prov.calls().is_empty(), "reading acted");
}

#[test]
fn a_run_shares_the_drivers_id_table_and_generation() {
    let d = desk(Policy::default(), vec![]);
    let win = window_id(&d, "Main Window");
    // The same ids work through the driver's own typed read API.
    let id: hf_driver_a11y::WindowId = win.parse().unwrap();
    assert_eq!(
        d.drv.window_infos(std::slice::from_ref(&id))[0]
            .as_ref()
            .unwrap()
            .title,
        "Main Window"
    );
    // A new listing makes every earlier id stale, for the run too.
    window_id(&d, "Main Window");
    let e = call(&d, "window_info", Some(&win), Value::Null).unwrap_err();
    assert!(e.to_string().contains("stale"), "{e}");
}

#[test]
fn an_act_op_goes_through_policy_approval_and_audit() {
    let d = desk(Policy::default(), vec![Answer::Deny]);
    let win = window_id(&d, "Main Window");
    let button = node_id(&d, &win, r#"button[name="Back"]"#);
    let e = call(&d, "click", Some(&button), Value::Null).unwrap_err();
    assert_eq!(failed_with(e), ActionError::NeedsApproval);
    assert!(d.prov.calls().is_empty());
    let recs = d.audit.records();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].run_id, "ops-1#1");
    assert_eq!(recs[0].kind, ActionKind::Click);
}

#[test]
fn an_allowed_act_op_acts_and_reports_what_it_could_verify() {
    let d = desk(allow_all(), vec![]);
    let win = window_id(&d, "Main Window");
    let field = node_id(&d, &win, r#"text_field[name="Search"]"#);
    let r = call(&d, "set_value", Some(&field), json!({ "value": "hello" })).unwrap();
    assert_eq!(r["dispatched"], true);
    assert_eq!(r["verified"], "true");
    assert!(!d.prov.calls().is_empty());
}

/// A target and arguments that pass validation for each act op, so the op reaches the approval
/// step. A new act op without a case here fails the test below: it must be added, and so be
/// proven to go through enforcement.
fn act_case(op: &str, window: &str, button: &str, field: &str) -> (Option<String>, Value) {
    let msg = json!({ "message": "m" });
    match op {
        "focus" | "click" => (Some(button.into()), Value::Null),
        "close_window" => (Some(window.into()), Value::Null),
        "invoke" => (Some(button.into()), json!({ "name": "press" })),
        "set_value" => (Some(field.into()), json!({ "value": "v" })),
        "type_text" => (Some(field.into()), json!({ "text": "t" })),
        "launch" => (None, json!({ "program": "true" })),
        "open" => (None, json!({ "target": "x" })),
        "approve" | "handoff" | "checkpoint" => (None, msg),
        other => panic!("act op {other} has no enforcement case: add one"),
    }
}

#[test]
fn every_act_op_is_refused_when_nobody_grants_even_if_policy_allows() {
    // Policy allows everything except approvals, which no policy can waive; with no approver
    // only the always-ask ops are refused. So run twice: once with the default policy (asks,
    // nobody answers) for every op, once with allow_all for the approval ops.
    let d = desk(Policy::default(), vec![]);
    let win = window_id(&d, "Main Window");
    let button = node_id(&d, &win, r#"button[name="Back"]"#);
    let field = node_id(&d, &win, r#"text_field[name="Search"]"#);
    let ops = d.drv.driver_caps().act_ops;
    assert!(!ops.is_empty());
    for op in &ops {
        let (target, args) = act_case(op, &win, &button, &field);
        let e = call(&d, op, target.as_deref(), args).unwrap_err();
        assert_eq!(failed_with(e), ActionError::NeedsApproval, "{op}");
    }
    assert!(d.prov.calls().is_empty(), "an act op reached the platform");
    let kinds: Vec<_> = d.audit.records().iter().map(|r| r.kind).collect();
    assert_eq!(kinds.len(), ops.len(), "every op wrote one audit record");

    let d = desk(allow_all(), vec![]);
    let win = window_id(&d, "Main Window");
    let button = node_id(&d, &win, r#"button[name="Back"]"#);
    let field = node_id(&d, &win, r#"text_field[name="Search"]"#);
    for op in ["approve", "handoff", "checkpoint"] {
        let (target, args) = act_case(op, &win, &button, &field);
        let e = call(&d, op, target.as_deref(), args).unwrap_err();
        assert_eq!(failed_with(e), ActionError::NeedsApproval, "{op}");
    }
}

#[test]
fn targets_and_arguments_are_checked_before_anything_runs() {
    let d = desk(allow_all(), vec![]);
    assert!(matches!(
        call(&d, "node_info", None, Value::Null),
        Err(OpError::MissingTarget)
    ));
    assert!(matches!(
        call(&d, "click", Some("not an id"), Value::Null),
        Err(OpError::BadTarget(_))
    ));
    let win = window_id(&d, "Main Window");
    let field = node_id(&d, &win, r#"text_field[name="Search"]"#);
    assert!(matches!(
        call(&d, "set_value", Some(&field), json!({ "value": 7 })),
        Err(OpError::BadArgs(_))
    ));
    assert!(matches!(
        call(&d, "invoke", Some(&field), Value::Null),
        Err(OpError::BadArgs(_))
    ));
    assert!(d.prov.calls().is_empty());
    assert!(
        d.audit.records().is_empty(),
        "nothing reached the enforcement path"
    );
}

#[test]
fn launch_and_open_ignore_the_target() {
    let d = desk(Policy::default(), vec![Answer::Deny, Answer::Deny]);
    let e = call(&d, "launch", Some("ignored"), json!({ "program": "true" })).unwrap_err();
    assert_eq!(failed_with(e), ActionError::NeedsApproval);
    let e = call(&d, "open", None, json!({ "target": "/tmp/x.txt" })).unwrap_err();
    assert_eq!(failed_with(e), ActionError::NeedsApproval);
}

#[test]
fn a_bad_selector_is_xa11ys_error_through_search() {
    let d = desk(Policy::default(), vec![]);
    let e = d.drv.search(&d.ctx, "[[[", Value::Null).unwrap_err();
    assert!(e.to_string().to_lowercase().contains("selector"), "{e}");
}

#[test]
fn an_op_called_without_a_run_context_says_so() {
    let d = desk(allow_all(), vec![]);
    let (_, op) = d.drv.ops().find("focus").unwrap();
    assert!(matches!(
        op(Some("g1:w1"), Value::Null, None),
        Err(OpError::NoContext)
    ));
}

fn clicks(n: usize) -> Vec<Step> {
    let mut steps = vec![Step {
        op: "search".into(),
        target: Some(r#"button[name="Back"]"#.into()),
        args: Value::Null,
    }];
    for _ in 0..n {
        steps.push(Step {
            op: "click".into(),
            target: Some("$op[0].nodes[0].id".into()),
            args: Value::Null,
        });
    }
    steps
}

#[test]
fn at_start_asks_once_for_the_plan_and_the_ops_then_run() {
    // One grant only: per-op asking would deny the second click.
    let d = desk(Policy::default(), vec![Answer::Grant]);
    let out = run_sequence(&d.drv, &d.ctx, &clicks(2), None).unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(d.prov.calls().len(), 2);
    let recs = d.audit.records();
    assert_eq!(
        recs.iter()
            .filter(|r| r.kind == ActionKind::Approve)
            .count(),
        1
    );
    assert_eq!(
        recs.iter().filter(|r| r.kind == ActionKind::Click).count(),
        2
    );
}

#[test]
fn a_denied_plan_runs_nothing() {
    let d = desk(Policy::default(), vec![Answer::Deny]);
    let e = run_sequence(&d.drv, &d.ctx, &clicks(2), None).unwrap_err();
    assert_eq!(failed_with(e.error), ActionError::NeedsApproval);
    assert!(d.prov.calls().is_empty());
}

#[test]
fn the_grant_ends_with_the_sequence() {
    let d = desk(Policy::default(), vec![Answer::Grant]);
    run_sequence(&d.drv, &d.ctx, &clicks(1), None).unwrap();
    // Nobody left to answer: a single op asks again and is denied.
    let found = d
        .drv
        .search(&d.ctx, r#"button[name="Back"]"#, Value::Null)
        .unwrap();
    let id = found["nodes"][0]["id"].as_str().unwrap().to_string();
    let e = call(&d, "click", Some(&id), Value::Null).unwrap_err();
    assert_eq!(failed_with(e), ActionError::NeedsApproval);
}

#[test]
fn a_call_can_ask_for_per_step_but_a_configured_per_step_cannot_be_loosened() {
    // Asked for per_step: the plan is not asked, each click is; the second is denied.
    let d = desk(Policy::default(), vec![Answer::Grant, Answer::Deny]);
    let e = run_sequence(&d.drv, &d.ctx, &clicks(2), Some(ApprovalMode::PerStep)).unwrap_err();
    assert_eq!(e.step, 2);
    assert_eq!(failed_with(e.error), ActionError::NeedsApproval);
    assert_eq!(d.prov.calls().len(), 1);
    // Configured per_step: asking for none does not help.
    let policy = Policy::default().with_sequence_approval(ApprovalMode::PerStep);
    let d = desk(policy, vec![]);
    let e = run_sequence(&d.drv, &d.ctx, &clicks(1), Some(ApprovalMode::None)).unwrap_err();
    assert_eq!(failed_with(e.error), ActionError::NeedsApproval);
}

#[test]
fn none_asks_nothing_but_the_approval_ops_and_denials_still_apply() {
    let policy = Policy::default()
        .with_sequence_approval(ApprovalMode::None)
        .with(ActionKind::Open, Rule::Deny);
    let d = desk(policy, vec![]);
    run_sequence(&d.drv, &d.ctx, &clicks(2), None).unwrap();
    assert_eq!(d.prov.calls().len(), 2);
    let ask = Step {
        op: "approve".into(),
        target: None,
        args: json!({ "message": "sure?" }),
    };
    let e = run_sequence(&d.drv, &d.ctx, &[ask], None).unwrap_err();
    assert_eq!(failed_with(e.error), ActionError::NeedsApproval);
    let open = Step {
        op: "open".into(),
        target: None,
        args: json!({ "target": "x" }),
    };
    let e = run_sequence(&d.drv, &d.ctx, &[open], None).unwrap_err();
    assert_eq!(failed_with(e.error), ActionError::Denied);
}

#[test]
fn two_runs_have_their_own_ids_and_plan_grants() {
    let d = desk(Policy::default(), vec![Answer::Grant]);
    let other = d.drv.start_run();
    // A plan granted in one run does not loosen the other run's ops.
    d.drv
        .begin_plan(&d.ctx, &clicks(1), ApprovalMode::AtStart)
        .unwrap();
    let found = d
        .drv
        .search(&d.ctx, r#"button[name="Back"]"#, Value::Null)
        .unwrap();
    let id = found["nodes"][0]["id"].as_str().unwrap().to_string();
    let (_, click) = d.drv.ops().find("click").unwrap();
    let e = click(Some(&id), Value::Null, Some(&other)).unwrap_err();
    assert_eq!(failed_with(e), ActionError::NeedsApproval);
    assert!(click(Some(&id), Value::Null, Some(&d.ctx)).is_ok());
    d.drv.end_plan(&d.ctx);
    let ids: Vec<String> = d.audit.records().iter().map(|r| r.run_id.clone()).collect();
    assert!(
        ids.contains(&"ops-1#1".to_string()) && ids.contains(&"ops-1#2".to_string()),
        "{ids:?}"
    );
}

fn search_then(op: &str, target: Option<&str>, args: Value) -> Vec<Step> {
    vec![
        Step {
            op: "search".into(),
            target: Some(r#"button[name="Back"]"#.into()),
            args: Value::Null,
        },
        Step {
            op: op.into(),
            target: target.map(Into::into),
            args,
        },
    ]
}

#[test]
fn a_step_that_takes_values_from_a_result_asks_for_itself() {
    // One grant for the plan; the launch program comes from a search result, so the human saw
    // only a placeholder and the launch must ask again (denied here).
    let d = desk(Policy::default(), vec![Answer::Grant, Answer::Deny]);
    let steps = search_then("launch", None, json!({ "program": "$op[0].nodes[0].name" }));
    let e = run_sequence(&d.drv, &d.ctx, &steps, None).unwrap_err();
    assert_eq!(e.step, 1);
    assert_eq!(failed_with(e.error), ActionError::NeedsApproval);
    // The same launch with a literal program rides the plan approval.
    let d = desk(Policy::default(), vec![Answer::Grant]);
    let steps = search_then("launch", None, json!({ "program": "true" }));
    assert!(run_sequence(&d.drv, &d.ctx, &steps, None).is_ok());
}

#[test]
fn mode_none_does_not_claim_a_human_approved() {
    let policy = Policy::default().with_sequence_approval(ApprovalMode::None);
    let d = desk(policy, vec![]);
    run_sequence(&d.drv, &d.ctx, &clicks(1), None).unwrap();
    let recs = d.audit.records();
    let click = recs.iter().find(|r| r.kind == ActionKind::Click).unwrap();
    assert_eq!(click.approval, None);
}

#[test]
fn a_plan_too_long_to_show_is_refused_before_asking() {
    let d = desk(Policy::default(), vec![Answer::Grant]);
    let mut steps = clicks(1);
    steps[1].args = json!({ "note": "x".repeat(5000) });
    let e = run_sequence(&d.drv, &d.ctx, &steps, None).unwrap_err();
    assert!(matches!(failed_with(e.error), ActionError::Refused(_)));
    assert!(d
        .audit
        .records()
        .iter()
        .all(|r| r.kind != ActionKind::Approve));
    assert!(d.prov.calls().is_empty());
}

#[test]
fn a_per_step_plan_clears_an_earlier_grant() {
    let d = desk(Policy::default(), vec![Answer::Grant]);
    d.drv
        .begin_plan(&d.ctx, &clicks(1), ApprovalMode::AtStart)
        .unwrap();
    d.drv
        .begin_plan(&d.ctx, &clicks(1), ApprovalMode::PerStep)
        .unwrap();
    let found = d
        .drv
        .search(&d.ctx, r#"button[name="Back"]"#, Value::Null)
        .unwrap();
    let id = found["nodes"][0]["id"].as_str().unwrap().to_string();
    let e = call(&d, "click", Some(&id), Value::Null).unwrap_err();
    assert_eq!(failed_with(e), ActionError::NeedsApproval);
    d.drv.end_plan(&d.ctx);
}

#[test]
fn an_empty_plan_asks_nothing() {
    let d = desk(Policy::default(), vec![]);
    assert!(run_sequence(&d.drv, &d.ctx, &[], None).unwrap().is_empty());
    assert!(d.audit.records().is_empty());
}
