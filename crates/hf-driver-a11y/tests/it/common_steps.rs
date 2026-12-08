//! The model calls have their parameters and no body yet; the human steps answer no without dialogs.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hf_driver::StepError;
use hf_driver_a11y::{
    A11yDriver, CallJevStepInput, CallLlmStepInput, UserConfirmStepInput, UserNotifyStepInput,
};
use pmcp::RequestHandlerExtra;

#[tokio::test]
async fn the_model_steps_are_unsupported_and_the_human_steps_are_denied_without_dialogs() {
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
        .await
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
        .await
        .unwrap_err()
    ));
    // Nothing is installed in this process, so the human cannot be asked: not a yes.
    let confirmed = d
        .user_confirm(
            UserConfirmStepInput {
                run_cxt: None,
                message: "ok?".into(),
                title: None,
                timeout_ms: None,
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(!confirmed.confirmed);
    let notified = d
        .user_notify(
            UserNotifyStepInput {
                run_cxt: None,
                message: "done".into(),
                title: None,
                timeout_ms: Some(1000),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(!notified.acknowledged);
}
