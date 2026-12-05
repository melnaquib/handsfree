#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;

use serde_json::json;

use super::*;
use crate::StepError;

fn recording() -> (CoordMiddleware, Arc<Mutex<Vec<Option<Value>>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let log = Arc::clone(&log);
        Box::pin(async move { log.lock().unwrap().push(run_cxt) })
    });
    (CoordMiddleware::new(turn), seen)
}

async fn call(m: &CoordMiddleware, mut args: Value) -> Value {
    let mut extra = RequestHandlerExtra::default();
    let context = ToolContext::new("a11y_click", "1");
    m.on_request("a11y_click", &mut args, &mut extra, &context)
        .await
        .unwrap();
    args
}

#[tokio::test]
async fn run_cxt_goes_to_step_turn_as_it_is_and_stays_in_the_args() {
    let (m, seen) = recording();
    let cxt = json!({"driver_id": "a11y", "plan_id": "p", "run_id": "r", "step_id": "s"});
    let args = call(&m, json!({"x": 1, "run_cxt": cxt})).await;
    assert_eq!(args["run_cxt"], cxt);
    assert_eq!(*seen.lock().unwrap(), [Some(cxt)]);
}

#[tokio::test]
async fn without_run_cxt_or_with_null_step_turn_gets_none() {
    let (m, seen) = recording();
    call(&m, json!({"x": 1})).await;
    call(&m, json!({"x": 1, "run_cxt": null})).await;
    assert_eq!(*seen.lock().unwrap(), [None, None]);
}

#[tokio::test]
async fn a_malformed_run_cxt_is_not_checked_here() {
    let (m, seen) = recording();
    call(&m, json!({"run_cxt": 5})).await;
    assert_eq!(*seen.lock().unwrap(), [Some(json!(5))]);
}

/// A middleware whose three hooks append to one log, in the order they run.
fn logging(
    eval: impl Fn(Value) -> Result<Value, StepError> + Send + Sync + 'static,
) -> (CoordMiddleware, Arc<Mutex<Vec<String>>>) {
    let log = Arc::new(Mutex::new(Vec::<String>::new()));
    let (l1, l2, l3) = (Arc::clone(&log), Arc::clone(&log), Arc::clone(&log));
    let turn: StepTurn = Arc::new(move |_| {
        let l = Arc::clone(&l1);
        Box::pin(async move { l.lock().unwrap().push("step_turn".into()) })
    });
    let eval: EvalOverrides = Arc::new(move |args, _| {
        l2.lock().unwrap().push("eval_overrides".into());
        let out = eval(args);
        Box::pin(async move { out })
    });
    let progress: ReportProgress = Arc::new(move |p, msg| {
        l3.lock()
            .unwrap()
            .push(format!("progress {p:?} {}", msg.unwrap_or_default()));
    });
    (
        CoordMiddleware::new(turn)
            .with_eval_overrides(eval)
            .with_report_progress(progress),
        log,
    )
}

#[tokio::test]
async fn a_request_runs_progress_turn_progress_eval_progress_in_that_order() {
    let (m, log) = logging(Ok);
    call(&m, json!({"x": 1})).await;
    assert_eq!(
        *log.lock().unwrap(),
        [
            "progress Some(0) step received",
            "step_turn",
            "progress Some(0) step turn",
            "eval_overrides",
            "progress Some(0) step ready",
        ]
    );
}

#[tokio::test]
async fn the_args_are_what_eval_overrides_returns() {
    let (m, _) = logging(|mut args| {
        args["x"] = json!(2);
        Ok(args)
    });
    let args = call(&m, json!({"x": 1})).await;
    assert_eq!(args, json!({"x": 2}));
}

#[tokio::test]
async fn an_eval_overrides_error_rejects_the_call() {
    let (m, log) = logging(|_| Err(StepError::BadArgs("no".into())));
    let mut args = json!({"x": 1});
    let mut extra = RequestHandlerExtra::default();
    let context = ToolContext::new("a11y_click", "1");
    let r = m
        .on_request("a11y_click", &mut args, &mut extra, &context)
        .await;
    assert!(r.is_err());
    assert_eq!(args, json!({"x": 1}), "the args are left as they were");
    assert_eq!(log.lock().unwrap().last().unwrap(), "eval_overrides");
}

#[tokio::test]
async fn without_hooks_the_args_go_through_as_they_are() {
    let (m, _) = recording();
    let args = call(&m, json!({"x": 1})).await;
    assert_eq!(args, json!({"x": 1}));
}
