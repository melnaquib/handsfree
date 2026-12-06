//! Fake dialogs are installed in this process. One test, because the hook is process-wide.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;
use std::time::Duration;

use hf_driver::human::{approve_plan, confirm, install, notify, DialogFuture};
use hf_driver::{ApprovalMode, Call, StepError, StepResult, StepSet};

/// The approval timeout the tests give.
const APPROVAL: Duration = Duration::from_secs(120);

/// What the fake dialogs were asked: `kind|title|message|timeout`.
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

fn other(_: String, _: String, _: Option<Duration>) -> DialogFuture {
    Box::pin(async { false })
}

fn nothing(_: Option<&str>, _: serde_json::Value) -> StepResult {
    Ok(serde_json::Value::Null)
}

fn call(step: &str, args: serde_json::Value) -> Call {
    Call {
        step: step.into(),
        target: Some("secret-target".into()),
        args,
    }
}

fn take() -> Vec<String> {
    std::mem::take(&mut *ASKED.lock().unwrap())
}

#[tokio::test]
async fn the_installed_dialogs_answer_and_the_plan_is_asked_once() {
    assert!(install(fake_confirm, fake_notify));
    assert!(!install(other, other), "a second install is refused");

    let t = Some(Duration::from_millis(250));
    assert!(confirm("T", "M", t).await);
    assert!(notify("T2", "M2", None).await);
    assert_eq!(take(), vec!["confirm|T|M|Some(250ms)", "notify|T2|M2|None"]);

    let mut steps = StepSet::<()>::new("t");
    steps.add_read("look", nothing).unwrap();
    steps.add_act("click", nothing).unwrap();
    steps.add_act("type", nothing).unwrap();
    let plan = [
        call("look", serde_json::Value::Null),
        call("click", serde_json::json!({ "text": "hunter2" })),
        call("type", serde_json::json!({ "text": "hunter2" })),
    ];

    // Yes: one question, step names in order, no argument or target, the approval timeout.
    approve_plan(&steps, &plan, ApprovalMode::AtStart, APPROVAL)
        .await
        .unwrap();
    let asked = take();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].starts_with("confirm|"), "{asked:?}");
    assert!(asked[0].ends_with("|Some(120s)"), "{asked:?}");
    let (look, click, ty) = (
        asked[0].find("look").unwrap(),
        asked[0].find("click").unwrap(),
        asked[0].find("type").unwrap(),
    );
    assert!(look < click && click < ty);
    assert!(!asked[0].contains("hunter2") && !asked[0].contains("secret-target"));

    // Mode none and read-only plans ask nothing.
    approve_plan(&steps, &plan, ApprovalMode::None, APPROVAL)
        .await
        .unwrap();
    approve_plan(&steps, &plan[..1], ApprovalMode::PerStep, APPROVAL)
        .await
        .unwrap();
    assert!(take().is_empty());

    // Stricter modes ask the same single question.
    approve_plan(&steps, &plan, ApprovalMode::PerStepAct, APPROVAL)
        .await
        .unwrap();
    approve_plan(&steps, &plan, ApprovalMode::PerStep, APPROVAL)
        .await
        .unwrap();
    assert_eq!(take().len(), 2);

    // No: denied.
    *YES.lock().unwrap() = false;
    let err = approve_plan(&steps, &plan, ApprovalMode::AtStart, APPROVAL)
        .await
        .unwrap_err();
    assert!(matches!(err, StepError::Denied(_)), "{err}");
    assert!(!confirm("T", "M", None).await);
}
