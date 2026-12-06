//! `user_confirm`, `user_notify` and `begin_plan` with fake dialogs installed. One test: the hook is
//! process-wide.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;
use std::time::Duration;

use hf_driver::human::DialogFuture;
use hf_driver::{human, ApprovalMode, Call, Driver};
use hf_driver_a11y::{A11yDriver, UserConfirmStepInput, UserNotifyStepInput};
use pmcp::RequestHandlerExtra;

/// What the fakes were asked: `kind|title|message|timeout`.
static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// What the fake confirm answers.
static YES: Mutex<bool> = Mutex::new(true);

fn fake_confirm(title: String, message: String, timeout: Option<Duration>) -> DialogFuture {
    ASKED
        .lock()
        .unwrap()
        .push(format!("confirm|{title}|{message}|{timeout:?}"));
    let yes = *YES.lock().unwrap();
    Box::pin(async move { yes })
}

fn fake_notify(title: String, message: String, timeout: Option<Duration>) -> DialogFuture {
    ASKED
        .lock()
        .unwrap()
        .push(format!("notify|{title}|{message}|{timeout:?}"));
    Box::pin(async { true })
}

fn take() -> Vec<String> {
    std::mem::take(&mut *ASKED.lock().unwrap())
}

#[tokio::test]
async fn the_steps_follow_the_installed_dialogs() {
    assert!(human::install(fake_confirm, fake_notify));
    let d = A11yDriver::default();

    let ask = async |d: &A11yDriver, title: Option<&str>, timeout_ms| {
        d.user_confirm(
            UserConfirmStepInput {
                run_cxt: None,
                message: "ok?".into(),
                title: title.map(Into::into),
                timeout_ms,
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap()
        .confirmed
    };
    assert!(ask(&d, None, None).await);
    assert!(ask(&d, Some("Mine"), Some(1500)).await);
    *YES.lock().unwrap() = false;
    assert!(!ask(&d, None, None).await);
    assert_eq!(
        take(),
        vec![
            "confirm|handsfree|ok?|None",
            "confirm|Mine|ok?|Some(1.5s)",
            "confirm|handsfree|ok?|None",
        ]
    );

    let out = d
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
    assert!(out.acknowledged);
    assert_eq!(take(), vec!["notify|handsfree|done|Some(1s)"]);

    // `begin_plan` goes through the hook. No step is registered in the driver's step set yet, so
    // no call counts as an act step and nothing is asked, whatever the mode.
    let calls = [Call {
        step: "click".into(),
        target: None,
        args: serde_json::Value::Null,
    }];
    d.begin_plan(&d.start_run(), &calls, ApprovalMode::PerStep)
        .await
        .unwrap();
    assert!(take().is_empty());
}
