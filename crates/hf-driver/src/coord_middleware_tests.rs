#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;

use serde_json::json;

use super::*;

fn recording() -> (CoordMiddleware, Arc<Mutex<Vec<Option<RunContext>>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let log = Arc::clone(&log);
        Box::pin(async move { log.lock().unwrap().push(run_cxt) })
    });
    (CoordMiddleware::new(turn), seen)
}

async fn call(
    m: &CoordMiddleware,
    mut args: Value,
) -> (pmcp::Result<()>, Value, RequestHandlerExtra) {
    let mut extra = RequestHandlerExtra::default();
    let context = ToolContext::new("a11y_click", "1");
    let result = m
        .on_request("a11y_click", &mut args, &mut extra, &context)
        .await;
    (result, args, extra)
}

#[tokio::test]
async fn run_cxt_is_copied_to_the_metadata_and_given_to_step_turn() {
    let (m, seen) = recording();
    let cxt = json!({"driver_id": "a11y", "plan_id": "p", "run_id": "r", "step_id": "s"});
    let (result, args, extra) = call(&m, json!({"x": 1, "run_cxt": cxt})).await;
    result.unwrap();
    assert_eq!(args["run_cxt"], cxt, "still in the args");
    let copied: Value = serde_json::from_str(extra.get_metadata(RUN_CXT_KEY).unwrap()).unwrap();
    assert_eq!(copied, cxt);
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].as_ref().unwrap().step_id, "s");
}

#[tokio::test]
async fn without_run_cxt_step_turn_gets_none() {
    let (m, seen) = recording();
    let (result, _, extra) = call(&m, json!({"x": 1})).await;
    result.unwrap();
    assert!(extra.get_metadata(RUN_CXT_KEY).is_none());
    assert_eq!(*seen.lock().unwrap(), [None]);
}

#[tokio::test]
async fn a_run_cxt_that_is_not_one_is_an_error_and_step_turn_is_not_called() {
    let (m, seen) = recording();
    let (result, _, _) = call(&m, json!({"run_cxt": {"plan_id": 5}})).await;
    assert!(result.is_err());
    assert!(seen.lock().unwrap().is_empty());
}
