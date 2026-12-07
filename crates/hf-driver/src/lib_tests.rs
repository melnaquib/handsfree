#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use serde::Deserialize;
use serde_json::{json, Value};

fn echo(target: Option<&str>, _: Value) -> StepResult {
    Ok(json!(target))
}
fn other(_: Option<&str>, _: Value, _: Option<&DriverRunContext>) -> StepResult {
    Ok(Value::Null)
}

fn two_maps() -> Result<StepSet<()>, BuildError> {
    let mut set = StepSet::new("test driver");
    set.add_read("echo", echo)?;
    set.add_act("other", other)?;
    set.add_act("renamed", third)?;
    Ok(set)
}
fn third(_: Option<&str>, _: Value) -> StepResult {
    Ok(Value::Null)
}

#[test]
fn names_default_to_the_function_name_and_can_be_renamed() {
    let caps = two_maps().unwrap().caps();
    assert_eq!(caps.read_steps, ["echo"]);
    assert_eq!(caps.act_steps, ["other", "renamed"]);
    assert_eq!(caps.description, "test driver");
}

#[test]
fn find_says_which_map_an_op_is_in() {
    let set = two_maps().unwrap();
    assert_eq!(set.find("echo").unwrap().0, StepKind::Read);
    assert_eq!(set.find("renamed").unwrap().0, StepKind::Act);
    assert!(set.find("nope").is_none());
    let (_, step) = set.find("echo").unwrap();
    let out = step(Some("g1:n1"), Value::Null, Some(&DriverRunContext::new(()))).unwrap();
    assert_eq!(out, json!("g1:n1"));
}

#[test]
fn one_name_cannot_be_in_both_maps_or_twice() {
    let mut set = StepSet::<()>::new("d");
    set.add_read("x", echo).unwrap();
    assert_eq!(set.add_act("x", other), Err(BuildError::DuplicateStep("x")));
    assert_eq!(
        set.add_read("x", other),
        Err(BuildError::DuplicateStep("x"))
    );
}

#[test]
fn discovery_is_declared_not_inferred() {
    let set = StepSet::<()>::new("d").with_discovery(Discovery {
        list_windows: true,
        search: false,
    });
    let caps = set.caps();
    assert!(caps.discovery.list_windows && !caps.discovery.search);
    assert!(!StepSet::<()>::new("d").caps().discovery.list_windows);
}

struct Bare(StepSet<()>);
impl Driver for Bare {
    type Run = ();
    fn steps(&self) -> &StepSet<()> {
        &self.0
    }
    fn start_run(&self) -> DriverRunContext<()> {
        DriverRunContext::empty()
    }
}

#[test]
fn a_driver_without_run_state_gets_an_empty_context_and_unsupported_discovery() {
    let d = Bare(two_maps().unwrap());
    let ctx = d.start_run();
    assert!(matches!(
        d.list_windows(&ctx, Value::Null),
        Err(StepError::Unsupported("list_windows"))
    ));
    assert!(matches!(
        d.search(&ctx, "button", Value::Null),
        Err(StepError::Unsupported("search"))
    ));
    assert_eq!(d.driver_caps().read_steps, ["echo"]);
}

struct Counter(StepSet<u32>);
impl Driver for Counter {
    type Run = u32;
    fn steps(&self) -> &StepSet<u32> {
        &self.0
    }
    fn start_run(&self) -> DriverRunContext<u32> {
        DriverRunContext::new(7)
    }
}

#[test]
fn start_run_can_be_overridden_to_carry_state() {
    let d = Counter(StepSet::new("c"));
    assert_eq!(d.start_run().state, 7);
}

#[derive(Deserialize, Debug, PartialEq)]
struct Args {
    #[serde(default)]
    depth: Option<u32>,
}

#[test]
fn null_args_are_an_empty_object_and_bad_args_are_typed() {
    assert_eq!(
        parse_args::<Args>(Value::Null).unwrap(),
        Args { depth: None }
    );
    assert_eq!(
        parse_args::<Args>(json!({"depth": 3})).unwrap(),
        Args { depth: Some(3) }
    );
    assert!(matches!(
        parse_args::<Args>(json!({"depth": "x"})),
        Err(StepError::BadArgs(_))
    ));
}

#[test]
fn targets_are_parsed_once() {
    assert_eq!(require_target::<u32>(Some("5")).unwrap(), 5);
    assert!(matches!(
        require_target::<u32>(None),
        Err(StepError::MissingTarget)
    ));
    assert!(matches!(
        require_target::<u32>(Some("x")),
        Err(StepError::BadTarget(_))
    ));
}

#[tokio::test]
async fn do_run_is_empty_and_a_driver_without_a_store_says_unsupported() {
    let d = Bare(two_maps().unwrap());
    assert_eq!(d.do_run("anything").await, Ok(()));
    let plan: Arc<dyn Plan> = Arc::new(SequencePlan::new("p"));
    assert_eq!(d.add_plan(plan), Err(DriverPlanError::Unsupported("plans")));
    assert_eq!(
        d.add_run(Run::new("p", 1)),
        Err(DriverPlanError::Unsupported("runs"))
    );
}

#[test]
fn a_plan_store_checks_runs_and_assigns_ids() {
    let store = PlanRuns::new();
    store.add_plan(Arc::new(SequencePlan::new("p"))).unwrap();
    assert_eq!(
        store.submit_run(Run::new("p", 2)),
        Err(DriverPlanError::UnknownPlan {
            plan_id: "p".into(),
            rev: 2
        })
    );
    let first = store.submit_run(Run::new("p", 1)).unwrap();
    let second = store.submit_run(Run::new("p", 1)).unwrap();
    assert_ne!(first, second);
    assert_eq!(store.get_run(&first).unwrap().id(), Some(first.as_str()));
    assert_eq!(
        store.submit_run(Run::new("p", 1).with_prerun("nope")),
        Err(DriverPlanError::UnknownPrerun("nope".into()))
    );
    assert!(store
        .submit_run(Run::new("p", 1).with_prerun(first.clone()))
        .is_ok());
    assert_eq!(
        store.submit_run(Run::new("p", 1).with_id(first.clone())),
        Err(DriverPlanError::DuplicateRun(first))
    );
    assert_eq!(
        store.submit_run(Run::new("p", 1).with_id(" ")),
        Err(DriverPlanError::EmptyRunId)
    );
}
