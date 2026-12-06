//! The common steps (model calls, talking to the human) have their parameters and no body yet.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hf_driver::StepError;
use hf_driver_a11y::{
    A11yDriver, CallJevStepInput, CallLlmStepInput, UserConfirmStepInput, UserNotifyStepInput,
};
use pmcp::RequestHandlerExtra;

#[test]
fn the_steps_exist_and_say_they_are_unsupported() {
    let d = A11yDriver::default();
    let unsupported = |e: StepError| matches!(e, StepError::Unsupported(_));
    assert!(unsupported(
        d.call_llm(
            CallLlmStepInput {
                run_cxt: None,
                prompt: "hi".into(),
                model: None
            },
            RequestHandlerExtra::default()
        )
        .unwrap_err()
    ));
    assert!(unsupported(
        d.call_jev(
            CallJevStepInput {
                run_cxt: None,
                input: "hi".into(),
                model: None
            },
            RequestHandlerExtra::default()
        )
        .unwrap_err()
    ));
    assert!(unsupported(
        d.user_confirm(
            UserConfirmStepInput {
                run_cxt: None,
                message: "ok?".into(),
                title: None,
                timeout_ms: None
            },
            RequestHandlerExtra::default()
        )
        .unwrap_err()
    ));
    assert!(unsupported(
        d.user_notify(
            UserNotifyStepInput {
                run_cxt: None,
                message: "done".into(),
                title: None,
                timeout_ms: Some(1000)
            },
            RequestHandlerExtra::default()
        )
        .unwrap_err()
    ));
}
