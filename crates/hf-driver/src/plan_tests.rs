#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::time::{Duration, SystemTime};

use serde_json::json;

use hf_core::Expr;

use super::*;
use crate::plan_tree::{BranchDef, LoopDef, SequenceDef};

fn step(title: &str) -> Node {
    Node::Step(StepSpec {
        title: title.into(),
        ..StepSpec::default()
    })
}

fn flat(n: usize) -> SequencePlan {
    SequencePlan::new("p1").with_nodes((1..=n).map(|i| step(&i.to_string())).collect())
}

fn cond() -> Expr {
    Expr {
        scheme: "cel".into(),
        kind: "bool".into(),
        body: "true".into(),
    }
}

#[test]
fn a_sequence_plan_has_its_id() {
    assert_eq!(SequencePlan::new("p1").id(), "p1");
}

#[test]
fn the_plan_gives_the_raw_step_spec_and_its_own_delays() {
    let plan = SequencePlan::new("p").with_nodes(vec![
        step("a"),
        Node::Step(StepSpec {
            pre_delay_ms: Some(10),
            post_delay_ms: Some(0),
            warn_on_fail: true,
            ..StepSpec::default()
        }),
    ]);
    // Not merged: the first step has no delays of its own, whatever the plan's are.
    let first = plan.step_spec("1").unwrap();
    assert_eq!((first.pre_delay_ms, first.post_delay_ms), (None, None));
    let second = plan.step_spec("2").unwrap();
    assert_eq!(
        (second.pre_delay_ms, second.post_delay_ms),
        (Some(10), Some(0))
    );
    assert!(plan.step_spec("3").is_none());
    assert!(!plan.warn_on_fail("2"), "the plan's own list is empty");
    assert_eq!(
        (plan.pre_delay_ms(), plan.post_delay_ms()),
        (Some(3000), Some(3000))
    );
    let plan = plan.with_delays(7, 8).with_warn_on_fail("1");
    assert_eq!(
        (plan.pre_delay_ms(), plan.post_delay_ms()),
        (Some(7), Some(8))
    );
    assert!(plan.warn_on_fail("1"));
}

#[test]
fn the_plan_delays_are_in_the_json_only_when_they_are_not_the_default() {
    let doc = serde_json::to_value(SequencePlan::new("p")).unwrap();
    assert!(doc.get("pre_delay_ms").is_none());
    let doc = serde_json::to_value(SequencePlan::new("p").with_delays(1, 2)).unwrap();
    assert_eq!(
        (doc["pre_delay_ms"].clone(), doc["post_delay_ms"].clone()),
        (json!(1), json!(2))
    );
    let plan: SequencePlan = serde_json::from_value(json!({"id": "p", "rev": 1})).unwrap();
    assert_eq!(plan.pre_delay_ms(), Some(3000));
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
    pr.add_plan(Arc::new(SequencePlan::new("p1"))).unwrap();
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
    pr.add_plan(Arc::new(SequencePlan::new("p1"))).unwrap();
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
    let p = flat(3);
    let run = Run::new("p1", 1);
    assert_eq!(p.next_steps(&run), ["1"]);
    let t = SystemTime::UNIX_EPOCH;
    run.complete("1", t, t, json!(null));
    assert_eq!(p.next_steps(&run), ["2"]);
    run.complete("2", t, t, json!(null));
    run.complete("3", t, t, json!(null));
    assert!(p.next_steps(&run).is_empty());
    assert_eq!(run.ended(), None);
}

#[test]
fn steps_go_in_tree_order_through_nested_sequences() {
    let inner = Node::Sequence(SequenceDef {
        steps: vec![step("a"), step("b")],
        ..SequenceDef::default()
    });
    let p = SequencePlan::new("p1").with_nodes(vec![step("x"), inner, step("y")]);
    let run = Run::new("p1", 1);
    let t = SystemTime::UNIX_EPOCH;
    let mut order = Vec::new();
    while let Some(id) = p.next_steps(&run).pop() {
        order.push(id.clone());
        run.complete(&id, t, t, json!(null));
    }
    assert_eq!(order, ["1", "2.1", "2.2", "3"]);
}

#[test]
fn no_steps_go_once_the_run_has_ended() {
    let p = flat(2);
    let run = Run::new("p1", 1);
    run.end("s9", Some(true));
    assert!(p.next_steps(&run).is_empty());
}

fn branch_plan() -> SequencePlan {
    // 1, then the branch 2 (then: 2-1.1, 2-1.2; else: 2-2.1), then 3.
    let branch = Node::Branch(BranchDef {
        title: String::new(),
        descr: String::new(),
        cond: cond(),
        then: vec![step("a"), step("b")],
        else_: vec![step("c")],
    });
    SequencePlan::new("p1").with_nodes(vec![step("x"), branch, step("z")])
}

fn finish(run: &Run, id: &str) {
    let t = SystemTime::UNIX_EPOCH;
    run.complete(id, t, t, json!(null));
}

#[test]
fn an_undecided_branch_node_is_given_as_itself_for_the_run_to_decide() {
    let p = branch_plan();
    let run = Run::new("p1", 1);
    finish(&run, "1");
    assert_eq!(p.next_steps(&run), ["2"]);
    let spec = p.branch("2").unwrap();
    assert_eq!((spec.branches, spec.cond), (2, cond()));
    assert!(p.branch("1").is_none() && p.branch("2-1.1").is_none() && p.branch("nope").is_none());
}

#[test]
fn a_decided_branch_goes_through_its_own_steps_and_then_on() {
    let p = branch_plan();
    let run = Run::new("p1", 1);
    finish(&run, "1");
    run.choose("2", 1);
    assert!(run.is_finished("2"));
    assert_eq!(p.next_steps(&run), ["2-1.1"]);
    finish(&run, "2-1.1");
    assert_eq!(p.next_steps(&run), ["2-1.2"]);
    finish(&run, "2-1.2");
    // The else branch is never walked.
    assert_eq!(p.next_steps(&run), ["3"]);
    finish(&run, "3");
    assert!(p.next_steps(&run).is_empty());

    let run = Run::new("p1", 1);
    finish(&run, "1");
    run.choose("2", 2);
    assert_eq!(p.next_steps(&run), ["2-2.1"]);
    finish(&run, "2-2.1");
    assert_eq!(p.next_steps(&run), ["3"]);
    assert_eq!(run.branches()["2"], 2);
}

#[test]
fn a_skipped_branch_node_goes_on_past_it() {
    let p = branch_plan();
    let run = Run::new("p1", 1);
    finish(&run, "1");
    run.skip("2", "no such branch");
    assert_eq!(p.next_steps(&run), ["3"]);
}

#[test]
fn a_loop_fails_the_run_naming_the_node() {
    let p = SequencePlan::new("p1").with_nodes(vec![Node::Loop(LoopDef::default())]);
    let run = Run::new("p1", 1);
    assert!(p.next_steps(&run).is_empty());
    assert!(run.failure().unwrap().message.contains("loop node 1"));
}

#[test]
fn a_steps_conditions_and_warn_flag_come_from_the_tree() {
    let spec = StepSpec {
        pre_conds: vec![cond()],
        post_conds: vec![cond(), cond()],
        warn_on_fail: true,
        ..StepSpec::default()
    };
    let p = SequencePlan::new("p1").with_nodes(vec![step("a"), Node::Step(spec)]);
    assert!(p.step_spec("1").unwrap().pre_conds.is_empty());
    let second = p.step_spec("2").unwrap();
    assert_eq!((second.pre_conds.len(), second.post_conds.len()), (1, 2));
    assert!(p.step_spec("nope").is_none());
    assert!(!p.step_spec("1").unwrap().warn_on_fail && second.warn_on_fail);
}

#[test]
fn kind_is_a_string_defaulting_to_sequence() {
    assert_eq!(SequencePlan::new("p1").kind(), "sequence");
    let p: SequencePlan = serde_json::from_value(json!({"id": "a", "rev": 1})).unwrap();
    assert_eq!(p.kind(), "sequence");
    let p: SequencePlan =
        serde_json::from_value(json!({"id": "a", "rev": 1, "kind": "fsm"})).unwrap();
    assert_eq!(p.kind(), "fsm");
}

#[test]
fn a_plan_without_steps_has_no_step_spec() {
    let p = SequencePlan::new("p1");
    assert!(p.step_spec("1").is_none());
}

#[test]
fn a_failure_stops_the_run_unless_the_plan_says_warn() {
    let p = flat(2).with_warn_on_fail("2");
    assert!(!p.warn_on_fail("1"));
    assert!(p.warn_on_fail("2"));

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
    let p = flat(2);
    let run = Run::new("p1", 1);
    run.skip("1", "pre-condition false");
    assert_eq!(p.next_steps(&run), ["2"]);
    assert_eq!(run.skipped()["1"], "pre-condition false");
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

fn rev_plan(rev: u64) -> Arc<dyn Plan> {
    Arc::new(SequencePlan::new("p1").with_rev(rev))
}

#[test]
fn two_revs_of_a_plan_coexist() {
    let pr = PlanRuns::new();
    pr.add_plan(rev_plan(2)).unwrap();
    pr.add_plan(rev_plan(1)).unwrap();
    pr.add_plan(rev_plan(3)).unwrap();
    assert_eq!(pr.plan_revs("p1"), vec![1, 2, 3]);
    assert!(pr.plan_revs("nope").is_empty());
    assert_eq!(pr.get_plan_rev("p1", 1).unwrap().rev(), 1);
    assert_eq!(pr.get_plan_rev("p1", 2).unwrap().rev(), 2);
}

#[test]
fn the_same_id_and_rev_twice_is_an_error() {
    let pr = PlanRuns::new();
    pr.add_plan(rev_plan(1)).unwrap();
    let err = pr.add_plan(rev_plan(1)).unwrap_err();
    assert_eq!(
        err,
        DuplicateRev {
            plan_id: "p1".into(),
            rev: 1
        }
    );
    assert_eq!(pr.plan_revs("p1"), vec![1]);
}

#[test]
fn the_latest_rev_wins_for_get_by_id() {
    let pr = PlanRuns::new();
    pr.add_plan(rev_plan(1)).unwrap();
    pr.add_plan(rev_plan(3)).unwrap();
    pr.add_plan(rev_plan(2)).unwrap();
    assert_eq!(pr.get_plan("p1").unwrap().rev(), 3);
}

#[tokio::test]
async fn wait_by_id_gives_the_latest_and_wait_rev_the_exact() {
    let pr = PlanRuns::new();
    pr.add_plan(rev_plan(1)).unwrap();
    pr.add_plan(rev_plan(2)).unwrap();
    let max = Duration::from_millis(50);
    assert_eq!(pr.wait_plan("p1", max).await.unwrap().rev(), 2);
    assert_eq!(pr.wait_plan_rev("p1", 1, max).await.unwrap().rev(), 1);
    assert!(matches!(
        pr.wait_plan_rev("p1", 9, max).await,
        Err(WaitError::Timeout)
    ));
}

#[test]
fn a_run_keeps_its_own_rev_after_a_newer_one_is_added() {
    let pr = PlanRuns::new();
    pr.add_plan(rev_plan(1)).unwrap();
    pr.add_run("r1", Arc::new(Run::new("p1", 1)));
    pr.add_plan(rev_plan(2)).unwrap();
    assert_eq!(pr.get_plan("p1").unwrap().rev(), 2);
    assert_eq!(pr.run_plan("r1").unwrap().rev(), 1);
    assert!(pr.run_plan("nope").is_none());
}

#[test]
fn results_are_one_shared_map_that_a_completion_replaces() {
    let run = Run::new("p1", 1);
    assert!(run.results().is_empty());
    let now = SystemTime::now();
    run.complete("1", now, now, json!({"a": 1}));
    let first = run.results();
    assert!(
        std::sync::Arc::ptr_eq(&first, &run.results()),
        "a read copies nothing"
    );
    run.complete("2", now, now, json!(2));
    // The map a reader holds does not change under it.
    assert_eq!(first.len(), 1);
    assert_eq!(run.results().len(), 2);
    assert_eq!(run.results()["1"], json!({"a": 1}));
}

#[test]
fn the_values_of_the_conditions_are_kept_by_step() {
    let run = Run::new("p1", 1);
    assert_eq!(run.pre_conds("1"), None);
    run.set_pre_conds("1", vec![true, false]);
    run.set_post_conds("1", vec![true]);
    assert_eq!(run.pre_conds("1"), Some(vec![true, false]));
    assert_eq!(run.post_conds("1"), Some(vec![true]));
}

#[test]
fn the_example_in_the_docs_is_a_plan_that_parses_and_gives_its_steps_in_order() {
    let text = include_str!("../docs/plan/example_seq.json");
    let plan: SequencePlan = serde_json::from_str(text).unwrap();
    assert_eq!(plan.id(), "open-and-type");
    let run = Run::new("open-and-type", 1);
    assert_eq!(plan.next_steps(&run), ["1"]);
    let spec = plan.step_spec("3").unwrap();
    assert_eq!(spec.method.as_deref(), Some("a11y_type_text"));
    assert_eq!((spec.pre_conds.len(), spec.post_conds.len()), (1, 1));
    // The same plan, written out again, is the same plan.
    let again: SequencePlan = serde_json::from_value(serde_json::to_value(&plan).unwrap()).unwrap();
    assert_eq!(again, plan);
}

#[test]
fn the_plan_schema_carries_the_doc_paragraphs() {
    let schema = serde_json::to_value(schemars::schema_for!(SequencePlan)).unwrap();
    let text = schema["description"].as_str().unwrap();
    for needle in [
        "How a plan connects to the step tools",
        "Running a step",
        "open-and-type",
    ] {
        assert!(text.contains(needle), "missing {needle}: {text}");
    }
}

#[test]
fn the_if_example_in_the_docs_is_a_plan_with_a_branch_whose_children_are_in_branches() {
    let plan: SequencePlan =
        serde_json::from_str(include_str!("../docs/plan/example_with_if.json")).unwrap();
    let ids: Vec<String> = plan.step_ids().iter().map(|(i, _)| i.to_string()).collect();
    assert_eq!(ids, ["1", "2", "2-1.1", "2-2.1"]);
    assert!(plan.branch("2").is_some());
    assert_eq!(plan.step_spec("2-1.1").unwrap().title, "save");
    assert_eq!(plan.step_spec("2-2.1").unwrap().title, "nothing to save");
}

#[test]
fn the_one_turn_example_has_a_plan_and_a_run_cxt_for_each_of_its_steps() {
    let calls: Vec<Value> =
        serde_json::from_str(include_str!("../docs/plan/example_one_turn.json")).unwrap();
    assert_eq!(calls[0]["tool"], "plan_and_run");
    let plan: SequencePlan =
        serde_json::from_value(calls[0]["arguments"]["plan"]["plan"].clone()).unwrap();
    let run_id = &calls[0]["arguments"]["run"]["run_id"];
    let ids: Vec<String> = plan.step_ids().iter().map(|(i, _)| i.to_string()).collect();
    assert_eq!(calls.len(), ids.len() + 1);
    for (call, id) in calls[1..].iter().zip(&ids) {
        let cxt = &call["arguments"]["run_cxt"];
        assert_eq!(cxt["plan_id"], plan.id(), "{call}");
        assert_eq!(&cxt["run_id"], run_id, "{call}");
        assert_eq!(cxt["step_id"], id.as_str(), "{call}");
        assert_eq!(cxt["driver_id"], "xa11y");
        // The call is for the tool the step names.
        assert_eq!(
            Some(call["tool"].as_str().unwrap()),
            plan.step_spec(id).unwrap().method.as_deref()
        );
    }
}

#[test]
fn the_schema_teaches_the_one_turn_way() {
    let schema = serde_json::to_value(schemars::schema_for!(SequencePlan)).unwrap();
    let text = schema["description"].as_str().unwrap();
    assert!(text.contains("Sending everything in one turn") && text.contains("search-spain"));
}
