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
        plan.eval_expr(&expr, &Run::new("p1", 1)).await,
        Err(StepError::Unsupported(_))
    ));
}

#[tokio::test]
async fn a_sequence_plans_step_turn_returns_at_once() {
    SequencePlan::new("p1").step_turn(None).await;
}

#[test]
fn a_run_remembers_what_was_completed() {
    let run = Run::new("p1", 1);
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
    let run = Run::new("p1", 1);
    let t = SystemTime::UNIX_EPOCH;
    run.complete("s1", t, t, json!(1));
    run.complete("s1", t, t, json!(2));
    assert_eq!(run.completed()["s1"].value, json!(2));
}

#[test]
fn plan_runs_keeps_plans_and_runs_by_id() {
    let pr = PlanRuns::new();
    pr.add_plan(Arc::new(SequencePlan::new("p1")));
    pr.add_run("r1", Arc::new(Run::new("p1", 1)));
    assert_eq!(pr.get_plan("p1").unwrap().id(), "p1");
    assert_eq!(pr.get_run("r1").unwrap().plan_id(), "p1");
    assert!(pr.get_plan("nope").is_none());
    assert!(pr.remove_run("r1").is_some());
    assert!(pr.get_run("r1").is_none());
}

#[tokio::test(start_paused = true)]
async fn wait_run_times_out_after_the_max_wait_it_is_given() {
    let pr = PlanRuns::new();
    let max = hf_config::Run::default().plan_max_time();
    assert!(matches!(
        pr.wait_run("r1", max).await,
        Err(WaitError::Timeout)
    ));
}

#[tokio::test]
async fn wait_plan_returns_a_plan_added_later() {
    let pr = Arc::new(PlanRuns::new());
    let waiter = {
        let pr = Arc::clone(&pr);
        tokio::spawn(async move {
            pr.wait_plan("p1", Duration::from_secs(5))
                .await
                .map(|p| p.id().to_string())
        })
    };
    tokio::task::yield_now().await;
    pr.add_plan(Arc::new(SequencePlan::new("p1")));
    assert_eq!(waiter.await.unwrap().unwrap(), "p1");
}

#[test]
fn a_plan_has_id_name_and_descr() {
    let p = SequencePlan::new("p1");
    assert_eq!((p.id(), p.name(), p.descr()), ("p1", "p1", ""));
    let p = p.with_name("Login").with_descr("Logs in");
    assert_eq!((p.name(), p.descr()), ("Login", "Logs in"));
}

#[test]
fn a_sequence_gives_the_first_step_not_yet_completed() {
    let p = SequencePlan::new("p1").with_steps(["a", "b", "c"]);
    let run = Run::new("p1", 1);
    assert_eq!(p.next_steps(&run), ["a"]);
    let t = SystemTime::UNIX_EPOCH;
    run.complete("a", t, t, json!(null));
    assert_eq!(p.next_steps(&run), ["b"]);
    run.complete("b", t, t, json!(null));
    run.complete("c", t, t, json!(null));
    assert!(p.next_steps(&run).is_empty());
}

#[test]
fn no_steps_go_once_the_run_has_ended() {
    let p = SequencePlan::new("p1").with_steps(["a", "b"]);
    let run = Run::new("p1", 1);
    run.end("s9", Some(true));
    assert!(p.next_steps(&run).is_empty());
}

#[test]
fn conditions_are_empty_by_default() {
    let p = SequencePlan::new("p1");
    assert!(p.pre_conds("a").is_empty() && p.post_conds("a").is_empty());
}

#[test]
fn a_failure_stops_the_run_unless_the_plan_says_warn() {
    let p = SequencePlan::new("p1")
        .with_steps(["a", "b"])
        .with_warn_on_fail("b");
    assert!(!p.warn_on_fail("a"));
    assert!(p.warn_on_fail("b"));

    let run = Run::new("p1", 1);
    run.warn("b", "slow");
    assert_eq!(run.ended(), None);
    assert_eq!(run.warnings().len(), 1);

    run.fail("a", "boom");
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    assert_eq!(run.failure().unwrap().step_id, "a");
    assert_eq!(run.end_step_id().as_deref(), Some("a"));
}

#[test]
fn run_end_maps_its_success_flag_and_the_first_end_stays() {
    for (flag, end) in [
        (Some(true), RunEnd::Success),
        (Some(false), RunEnd::Failure),
        (None, RunEnd::Unspecified),
    ] {
        let run = Run::new("p1", 1);
        run.end("s9", flag);
        assert_eq!(run.ended(), Some(end));
    }
    let run = Run::new("p1", 1);
    assert!(run.end("s1", Some(true)));
    assert!(!run.end("s2", Some(false)));
    assert_eq!(run.ended(), Some(RunEnd::Success));
    assert_eq!(run.end_step_id().as_deref(), Some("s1"));
}

#[test]
fn a_skipped_step_is_passed_over_and_the_run_goes_on() {
    let p = SequencePlan::new("p1").with_steps(["a", "b"]);
    let run = Run::new("p1", 1);
    run.skip("a", "pre-condition false");
    assert_eq!(p.next_steps(&run), ["b"]);
    assert_eq!(run.skipped()["a"], "pre-condition false");
    assert_eq!(run.ended(), None);
}

#[test]
fn a_run_may_name_a_prerun_and_carry_a_waiton_mark() {
    let run = Run::new("p1", 1);
    assert_eq!((run.prerun(), run.waiton()), (None, None));
    let run = Run::new("p1", 1)
        .with_prerun("r0")
        .with_waiton("camera-ready");
    assert_eq!(
        (run.prerun(), run.waiton()),
        (Some("r0"), Some("camera-ready"))
    );
}

#[test]
fn a_plan_has_a_revision_and_a_run_names_it() {
    assert_eq!(SequencePlan::new("p1").rev(), 1);
    let p = SequencePlan::new("p1").with_rev(4);
    assert_eq!(p.rev(), 4);
    let run = Run::new(p.id(), p.rev());
    assert_eq!((run.plan_id(), run.plan_rev()), ("p1", 4));
}
