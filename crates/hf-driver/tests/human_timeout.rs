//! The plan question gives up: a dialog that nobody answers is No. One test file, because the
//! installed dialogs are process-wide; the clock is paused so nothing really waits.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::time::Duration;

use hf_driver::human::{approve_plan, install, DialogFuture};
use hf_driver::{ApprovalMode, Call, StepError, StepResult, StepSet};

/// A confirm that never answers, whatever timeout it is given (a box that ignores it).
fn never(_: String, _: String, _: Option<Duration>) -> DialogFuture {
    Box::pin(std::future::pending())
}

fn nothing(_: Option<&str>, _: serde_json::Value) -> StepResult {
    Ok(serde_json::Value::Null)
}

#[tokio::test(start_paused = true)]
async fn a_plan_question_nobody_answers_is_denied_after_the_timeout() {
    assert!(install(never, never));
    let mut steps = StepSet::<()>::new("t");
    steps.add_act("click", nothing).unwrap();
    let plan = [Call {
        step: "click".into(),
        target: None,
        args: serde_json::Value::Null,
    }];

    let start = tokio::time::Instant::now();
    let err = approve_plan(
        &steps,
        &plan,
        ApprovalMode::AtStart,
        Duration::from_millis(50),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, StepError::Denied(_)), "{err}");
    assert!(err.to_string().contains("in time"), "{err}");
    assert_eq!(start.elapsed(), Duration::from_millis(50));
}
