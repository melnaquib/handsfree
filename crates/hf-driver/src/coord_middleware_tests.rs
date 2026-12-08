#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Mutex;

use serde_json::json;

use super::*;

type Log = Arc<Mutex<Vec<String>>>;

/// A driver's hooks that append to `log`, in the order they run, each line starting with the
/// driver's id.
fn hooks(id: &str, log: &Log) -> DriverHooks {
    let (l1, l3) = (Arc::clone(log), Arc::clone(log));
    let (i1, i3) = (id.to_string(), id.to_string());
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let (l, i) = (Arc::clone(&l1), i1.clone());
        Box::pin(async move {
            l.lock()
                .unwrap()
                .push(format!("{i} step_turn {}", run_cxt.unwrap_or(Value::Null)));
            Ok(())
        })
    });
    let progress: ReportProgress = Arc::new(move |p, msg| {
        l3.lock()
            .unwrap()
            .push(format!("{i3} progress {p:?} {}", msg.unwrap_or_default()));
    });
    DriverHooks::new(id, turn).with_report_progress(progress)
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
async fn a_request_runs_progress_turn_progress_progress_in_that_order() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log)]);
    let c = cxt("a");
    call(&m, json!({"x": 1, "run_cxt": c})).await;
    assert_eq!(
        *log.lock().unwrap(),
        [
            "a progress Some(0) step received".to_string(),
            format!("a step_turn {c}"),
            "a progress Some(0) step turn".to_string(),
            "a progress Some(0) step ready".to_string(),
        ]
    );
}

#[tokio::test]
async fn run_cxt_stays_in_the_args() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log)]);
    let args = call(&m, json!({"x": 1, "run_cxt": cxt("a")})).await;
    assert_eq!(args["run_cxt"], cxt("a"));
}

#[tokio::test]
async fn the_args_go_through_as_they_are_for_now() {
    // `eval_overrides` is the middleware's and empty: even `args_overrides` leaves the args alone.
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log)]);
    let mut run_cxt = cxt("a");
    run_cxt["args_overrides"] = json!({"x": {"scheme": "cel", "kind": "json", "body": "2"}});
    let args = call(&m, json!({"x": 1, "run_cxt": run_cxt.clone()})).await;
    assert_eq!(args, json!({"x": 1, "run_cxt": run_cxt}));
}

#[tokio::test]
async fn the_driver_is_found_by_run_cxt_driver_id() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log), hooks("b", &log)]);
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
        let m = CoordMiddleware::new(vec![hooks("a", &log)]);
        let args = call(&m, json!({"x": 1, "run_cxt": run_cxt.clone()})).await;
        assert_eq!(args, json!({"x": 1, "run_cxt": run_cxt}));
        assert!(log.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_request_without_run_cxt_goes_through_untouched() {
    let log = Log::default();
    let m = CoordMiddleware::new(vec![hooks("a", &log)]);
    let args = call(&m, json!({"x": 1})).await;
    assert_eq!(args, json!({"x": 1}));
    assert!(log.lock().unwrap().is_empty());
}

#[tokio::test]
async fn hooks_without_progress_leave_the_args_and_say_nothing() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let log = Arc::clone(&log);
        Box::pin(async move {
            log.lock().unwrap().push(run_cxt);
            Ok(())
        })
    });
    let m = CoordMiddleware::new(vec![DriverHooks::new("a", turn)]);
    let args = call(&m, json!({"x": 1, "run_cxt": cxt("a")})).await;
    assert_eq!(args["x"], json!(1));
    assert_eq!(*seen.lock().unwrap(), [Some(cxt("a"))]);
}

#[tokio::test]
async fn the_tools_result_goes_to_the_drivers_complete_step_hook() {
    let told = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&told);
    let turn: StepTurn = Arc::new(|_| Box::pin(async { Ok(()) }));
    let result: CompleteStepHook = Arc::new(move |cxt, res| log.lock().unwrap().push((cxt, res)));
    let m = CoordMiddleware::new(vec![DriverHooks::new("a", turn).with_complete_step(result)]);
    let context = ToolContext::new("t", "req-1");
    let mut extra = RequestHandlerExtra::default();
    let mut args = json!({"run_cxt": cxt("a")});
    m.on_request("t", &mut args, &mut extra, &context)
        .await
        .unwrap();
    m.on_response("t", &mut Ok(json!({"ok": 1})), &context)
        .await
        .unwrap();
    // A second response for the same request is not told again; an error goes as its text.
    m.on_response("t", &mut Ok(json!(2)), &context)
        .await
        .unwrap();
    let other = ToolContext::new("t", "req-2");
    m.on_request("t", &mut json!({"run_cxt": cxt("a")}), &mut extra, &other)
        .await
        .unwrap();
    m.on_response("t", &mut Err(pmcp::Error::internal("boom")), &other)
        .await
        .unwrap();
    let told = told.lock().unwrap();
    assert_eq!(told.len(), 2, "{told:?}");
    assert_eq!(told[0], (Some(cxt("a")), Ok(json!({"ok": 1}))));
    assert!(matches!(&told[1], (Some(_), Err(e)) if e.contains("boom")));
}

#[tokio::test]
async fn a_response_for_a_request_the_middleware_did_not_note_is_not_told() {
    let told = Arc::new(Mutex::new(0));
    let n = Arc::clone(&told);
    let turn: StepTurn = Arc::new(|_| Box::pin(async { Ok(()) }));
    let result: CompleteStepHook = Arc::new(move |_, _| *n.lock().unwrap() += 1);
    let m = CoordMiddleware::new(vec![DriverHooks::new("a", turn).with_complete_step(result)]);
    m.on_response("t", &mut Ok(json!(1)), &ToolContext::new("t", "x"))
        .await
        .unwrap();
    assert_eq!(*told.lock().unwrap(), 0);
}

#[tokio::test]
async fn a_request_that_failed_is_forgotten() {
    let told = Arc::new(Mutex::new(0));
    let n = Arc::clone(&told);
    let turn: StepTurn = Arc::new(|_| Box::pin(async { Ok(()) }));
    let result: CompleteStepHook = Arc::new(move |_, _| *n.lock().unwrap() += 1);
    let m = CoordMiddleware::new(vec![DriverHooks::new("a", turn).with_complete_step(result)]);
    let context = ToolContext::new("t", "req-1");
    let mut extra = RequestHandlerExtra::default();
    let mut args = json!({"run_cxt": cxt("a")});
    m.on_request("t", &mut args, &mut extra, &context)
        .await
        .unwrap();
    assert_eq!(m.in_flight().len(), 1);
    m.on_error("t", &pmcp::Error::internal("rejected"), &context)
        .await
        .unwrap();
    assert!(m.in_flight().is_empty());
    // Nothing is told: the tool did not run.
    assert_eq!(*told.lock().unwrap(), 0);
}

#[tokio::test]
async fn a_step_that_will_not_run_is_rejected_with_its_reason_and_forgotten() {
    let told = Arc::new(Mutex::new(0));
    let n = Arc::clone(&told);
    let turn: StepTurn = Arc::new(|_| {
        Box::pin(async {
            Err("step 2-2,1 is in branch 2 of node 2, and branch 1 was taken".to_string())
        })
    });
    let result: CompleteStepHook = Arc::new(move |_, _| *n.lock().unwrap() += 1);
    let m = CoordMiddleware::new(vec![DriverHooks::new("a", turn).with_complete_step(result)]);
    let context = ToolContext::new("t", "req-9");
    let mut extra = RequestHandlerExtra::default();
    let mut args = json!({"run_cxt": cxt("a")});
    let err = m
        .on_request("t", &mut args, &mut extra, &context)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("branch 1 was taken"), "{err}");
    // Nothing is waiting for the tool's result, and nothing is told.
    assert!(m.in_flight().is_empty());
    m.on_response("t", &mut Ok(json!(1)), &context)
        .await
        .unwrap();
    assert_eq!(*told.lock().unwrap(), 0);
}

fn prefixed(log: &Log) -> DriverHooks {
    hooks("a", log).with_tool_prefix("a11y")
}

#[tokio::test]
async fn a_step_tool_without_a_run_cxt_is_rejected_when_the_flag_is_on() {
    let log: Log = Arc::default();
    let m = CoordMiddleware::new(vec![prefixed(&log)]).reject_without_run_cxt(true);
    for mut args in [
        json!({"target": "x"}),
        json!({"target": "x", "run_cxt": null}),
        json!({"target": "x", "run_cxt": {}}),
    ] {
        let err = try_call(&m, &mut args).await.unwrap_err().to_string();
        assert!(
            err.contains("without a `run_cxt`") && err.contains("plan_and_run"),
            "{err}"
        );
    }
    assert!(log.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_flag_leaves_other_calls_alone() {
    let log: Log = Arc::default();
    let on = CoordMiddleware::new(vec![prefixed(&log)]).reject_without_run_cxt(true);
    let mut extra = RequestHandlerExtra::default();
    // A tool that is not the driver's step tool (`plan_and_run`, a name that only starts alike).
    for tool in ["plan_and_run", "a11yx_click", "add"] {
        let context = ToolContext::new(tool, "1");
        let mut args = json!({});
        assert!(on
            .on_request(tool, &mut args, &mut extra, &context)
            .await
            .is_ok());
    }
    // A step call with a run_cxt goes its way.
    let mut args = json!({"run_cxt": cxt("a")});
    assert!(try_call(&on, &mut args).await.is_ok());
    // The flag off (the default of `new`): a call without run_cxt goes through.
    let off = CoordMiddleware::new(vec![prefixed(&log)]);
    let mut args = json!({"target": "x"});
    assert!(try_call(&off, &mut args).await.is_ok());
}
