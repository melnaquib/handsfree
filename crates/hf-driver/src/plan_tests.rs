#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::*;

#[test]
fn a_sequence_plan_has_its_id() {
    assert_eq!(SequencePlan::new("p1").id(), "p1");
}

#[tokio::test]
async fn a_sequence_plan_does_not_evaluate_exprs_yet() {
    let plan = SequencePlan::new("p1");
    let expr = Expr {
        scheme: "cel".into(),
        kind: "json".into(),
        body: "1".into(),
    };
    assert!(matches!(
        plan.eval_expr(&expr).await,
        Err(StepError::Unsupported(_))
    ));
}

#[tokio::test]
async fn a_sequence_plans_step_turn_returns_at_once() {
    SequencePlan::new("p1").step_turn(None).await;
}

#[test]
fn a_run_remembers_what_was_completed() {
    let run = MemoryRun::new("p1");
    assert_eq!(run.plan_id(), "p1");
    assert!(run.completed().is_empty());
    let start = SystemTime::UNIX_EPOCH;
    let end = start + Duration::from_secs(2);
    run.complete("s1", start, end, json!({"ok": true}));
    let done = run.completed();
    assert_eq!(done.len(), 1);
    let s1 = &done["s1"];
    assert_eq!((s1.start, s1.end), (start, end));
    assert_eq!(s1.value, json!({"ok": true}));
}

#[test]
fn completing_a_step_again_replaces_it() {
    let run = MemoryRun::new("p1");
    let t = SystemTime::UNIX_EPOCH;
    run.complete("s1", t, t, json!(1));
    run.complete("s1", t, t, json!(2));
    assert_eq!(run.completed()["s1"].value, json!(2));
}

#[test]
fn plan_runs_default_waits_for_the_default_setting() {
    assert_eq!(PlanRuns::default().max_wait(), Duration::from_secs(15 * 60));
}

#[test]
fn plan_runs_keeps_plans_and_runs_by_id() {
    let pr = PlanRuns::default();
    pr.add_plan(Arc::new(SequencePlan::new("p1")));
    pr.add_run("r1", Arc::new(MemoryRun::new("p1")));
    assert_eq!(pr.get_plan("p1").unwrap().id(), "p1");
    assert_eq!(pr.get_run("r1").unwrap().plan_id(), "p1");
    assert!(pr.get_plan("nope").is_none());
    assert!(pr.remove_run("r1").is_some());
    assert!(pr.get_run("r1").is_none());
}

#[tokio::test(start_paused = true)]
async fn wait_run_times_out_after_max_wait() {
    let pr = PlanRuns::new(Duration::from_secs(3));
    assert!(matches!(pr.wait_run("r1").await, Err(WaitError::Timeout)));
}

#[tokio::test]
async fn wait_plan_returns_a_plan_added_later() {
    let pr = Arc::new(PlanRuns::default());
    let waiter = {
        let pr = Arc::clone(&pr);
        tokio::spawn(async move { pr.wait_plan("p1").await.map(|p| p.id().to_string()) })
    };
    tokio::task::yield_now().await;
    pr.add_plan(Arc::new(SequencePlan::new("p1")));
    assert_eq!(waiter.await.unwrap().unwrap(), "p1");
}
