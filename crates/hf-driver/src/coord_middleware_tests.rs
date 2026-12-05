#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;

use serde_json::json;

use super::*;
use crate::StepError;

type Log = Arc<Mutex<Vec<String>>>;

/// A driver's hooks that append to `log`, in the order they run, each line starting with the
/// driver's id. `eval` is what `eval_overrides` does with the args.
fn hooks(
    id: &str,
    log: &Log,
    eval: impl Fn(Value) -> Result<Value, StepError> + Send + Sync + 'static,
) -> DriverHooks {
    let (l1, l2, l3) = (Arc::clone(log), Arc::clone(log), Arc::clone(log));
    let (i1, i2, i3) = (id.to_string(), id.to_string(), id.to_string());
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let (l, i) = (Arc::clone(&l1), i1.clone());
        Box::pin(async move {
            l.lock()
                .unwrap()
                .push(format!("{i} step_turn {}", run_cxt.unwrap_or(Value::Null)));
        })
    });
    let eval: EvalOverrides = Arc::new(move |args, _| {
        l2.lock().unwrap().push(format!("{i2} eval_overrides"));
        let out = eval(args);
        Box::pin(async move { out })
    });
    let progress: ReportProgress = Arc::new(move |p, msg| {
        l3.lock()
            .unwrap()
            .push(format!("{i3} progress {p:?} {}", msg.unwrap_or_default()));
    });
    DriverHooks::new(id, turn)
        .with_eval_overrides(eval)
        .with_report_progress(progress)
}

fn cxt(driver_id: &str) -> Value {
    json!({"driver_id": driver_id, "plan_id": "p", "run_id": "r", "step_id": "s"})
}

async fn try_call(m: &CoordMiddleware, args: &mut Value) -> pmcp::Result<()> {
    let mut extra = RequestHandlerExtra::default();
    let context = ToolContext::new("a11y_click", "1");
    m.on_request("a11y_click", args, &mut extra, &context).await
}

async fn call(m: &CoordMiddleware, mut args: Value) -> Value {
    try_call(m, &mut args).await.unwrap();
    args
}

#[tokio::test]
async fn a_request_runs_progress_turn_progress_eval_progress_in_that_order() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log, Ok)]);
    let c = cxt("a");
    call(&m, json!({"x": 1, "run_cxt": c})).await;
    assert_eq!(
        *log.lock().unwrap(),
        [
            "a progress Some(0) step received".to_string(),
            format!("a step_turn {c}"),
            "a progress Some(0) step turn".to_string(),
            "a eval_overrides".to_string(),
            "a progress Some(0) step ready".to_string(),
        ]
    );
}

#[tokio::test]
async fn run_cxt_stays_in_the_args() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log, Ok)]);
    let args = call(&m, json!({"x": 1, "run_cxt": cxt("a")})).await;
    assert_eq!(args["run_cxt"], cxt("a"));
}

#[tokio::test]
async fn the_args_are_what_eval_overrides_returns() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log, |mut args| {
        args["x"] = json!(2);
        Ok(args)
    })]);
    let args = call(&m, json!({"x": 1, "run_cxt": cxt("a")})).await;
    assert_eq!(args["x"], json!(2));
}

#[tokio::test]
async fn an_eval_overrides_error_rejects_the_call_and_leaves_the_args() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log, |_| {
        Err(StepError::BadArgs("no".into()))
    })]);
    let mut args = json!({"x": 1, "run_cxt": cxt("a")});
    assert!(try_call(&m, &mut args).await.is_err());
    assert_eq!(args, json!({"x": 1, "run_cxt": cxt("a")}));
    assert_eq!(log.lock().unwrap().last().unwrap(), "a eval_overrides");
}

#[tokio::test]
async fn the_driver_is_found_by_run_cxt_driver_id() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log, Ok), hooks("b", &log, Ok)]);
    call(&m, json!({"run_cxt": cxt("b")})).await;
    let log = log.lock().unwrap();
    assert!(!log.is_empty());
    assert!(log.iter().all(|line| line.starts_with("b ")), "{log:?}");
}

#[tokio::test]
async fn a_request_no_driver_owns_goes_through_untouched() {
    for run_cxt in [
        json!(null),
        json!(5),
        cxt("nobody"),
        json!({"plan_id": "p"}),
    ] {
        let log = Log::default();
        let m = CoordMiddleware::new(vec![hooks("a", &log, Ok)]);
        let args = call(&m, json!({"x": 1, "run_cxt": run_cxt.clone()})).await;
        assert_eq!(args, json!({"x": 1, "run_cxt": run_cxt}));
        assert!(log.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_request_without_run_cxt_goes_through_untouched() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log, Ok)]);
    let args = call(&m, json!({"x": 1})).await;
    assert_eq!(args, json!({"x": 1}));
    assert!(log.lock().unwrap().is_empty());
}

#[tokio::test]
async fn hooks_without_eval_or_progress_leave_the_args_and_say_nothing() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let log = Arc::clone(&log);
        Box::pin(async move { log.lock().unwrap().push(run_cxt) })
    });
    let m = CoordMiddleware::new(vec![DriverHooks::new("a", turn)]);
    let args = call(&m, json!({"x": 1, "run_cxt": cxt("a")})).await;
    assert_eq!(args["x"], json!(1));
    assert_eq!(*seen.lock().unwrap(), [Some(cxt("a"))]);
}
