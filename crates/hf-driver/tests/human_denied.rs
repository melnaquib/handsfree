//! Nothing is installed in this process: everything that needs the human is denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hf_driver::human::{approve_plan, confirm, notify};
use hf_driver::{ApprovalMode, Call, StepError, StepResult, StepSet};

fn nothing(_: Option<&str>, _: serde_json::Value) -> StepResult {
    Ok(serde_json::Value::Null)
}

fn call(step: &str) -> Call {
    Call {
        step: step.into(),
        target: None,
        args: serde_json::Value::Null,
    }
}

#[test]
fn with_nothing_installed_everything_is_denied() {
    assert!(!confirm("t", "m", None));
    assert!(!notify("t", "m", None));

    let mut steps = StepSet::<()>::new("t");
    steps.add_read("look", nothing).unwrap();
    steps.add_act("click", nothing).unwrap();

    for mode in [
        ApprovalMode::AtStart,
        ApprovalMode::PerStepAct,
        ApprovalMode::PerStep,
    ] {
        let err = approve_plan(&steps, &[call("click")], mode).unwrap_err();
        assert!(matches!(err, StepError::Denied(_)), "{mode:?}: {err}");
    }
    // Nothing to approve: mode none, or only reads.
    approve_plan(&steps, &[call("click")], ApprovalMode::None).unwrap();
    approve_plan(&steps, &[call("look")], ApprovalMode::AtStart).unwrap();
    approve_plan(&steps, &[], ApprovalMode::PerStep).unwrap();
}
