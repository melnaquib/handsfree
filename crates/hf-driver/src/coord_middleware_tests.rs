#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;

use serde_json::json;

use super::*;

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
