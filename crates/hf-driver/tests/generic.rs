//! The generic steps have their parameters and no body yet.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hf_driver::generic::{call_jev, call_llm, user_confirm, user_notify};
use hf_driver::StepError;

#[test]
fn the_steps_exist_and_say_they_are_unsupported() {
    let unsupported = |e: StepError| matches!(e, StepError::Unsupported(_));
    assert!(unsupported(call_llm("hi".into(), None).unwrap_err()));
    assert!(unsupported(call_jev("hi".into(), None).unwrap_err()));
    assert!(unsupported(
        user_confirm("ok?".into(), None, None).unwrap_err()
    ));
    assert!(unsupported(
        user_notify("done".into(), None, Some(1000)).unwrap_err()
    ));
}
