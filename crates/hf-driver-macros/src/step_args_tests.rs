#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::parse;

fn args(text: &str) -> darling::Result<StepProcArgs> {
    parse(text.parse().unwrap(), true)
}

#[test]
fn no_arguments_leaves_every_member_none_except_the_tags_read_only() {
    let mut a = args("").unwrap();
    assert_eq!(a.safety.take().unwrap().read_only, Some(true));
    assert_eq!(a, StepProcArgs::default());
}

#[test]
fn every_group_and_member_parses() {
    let a = args(
        r#"safety(destructive = false, idempotent = true, open_world = false),
           limits(timeout_ms = 500, cancellable = true, max_result_bytes = 1000),
           security(permission = "input", sensitive_output = true),
           plan(settle_delay_ms = 300, screenshot = "before_after", changes_ui = false,
                save_point = "marks", uses_input = false, needs_focus = false,
                human_ix = "wait")"#,
    )
    .unwrap();
    assert_eq!(a.safety.unwrap().destructive, Some(false));
    assert_eq!(a.limits.unwrap().timeout_ms, Some(500));
    assert_eq!(a.security.unwrap().permission.as_deref(), Some("input"));
    let plan = a.plan.unwrap();
    assert_eq!(plan.screenshot, Some(StepScreenshot::BeforeAfter));
    assert_eq!(plan.save_point, Some(StepSavePoint::Marks));
    assert_eq!(plan.human_ix, Some(StepHumanIx::Wait));
}

#[test]
fn an_unknown_member_or_value_is_an_error() {
    assert!(args("safety(destructiv = true)").is_err());
    assert!(args(r#"plan(screenshot = "sometimes")"#).is_err());
    assert!(args(r#"plan(human_ix = "maybe")"#).is_err());
    assert!(args("colour = 1").is_err());
}

#[test]
fn read_only_is_set_by_the_tag_and_cannot_be_written() {
    let e = args("safety(read_only = true)").unwrap_err();
    assert!(e.to_string().contains("read_only"), "{e}");
}
