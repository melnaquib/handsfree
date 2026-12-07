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
async fn a_driver_without_a_store_says_unsupported_and_has_no_runs() {
    let d = Bare(two_maps().unwrap());
    assert_eq!(
        d.do_run("anything").await,
        Err(DriverPlanError::UnknownRun("anything".into()))
    );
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

/// A driver with a plan store whose `run_step` and `complete_step` are filled in, to see the loop.
struct Stored {
    maps: StepSet<()>,
    store: PlanRuns,
    fail_on: Option<&'static str>,
    done: std::sync::Mutex<Vec<String>>,
}
impl Driver for Stored {
    type Run = ();
    fn steps(&self) -> &StepSet<()> {
        &self.maps
    }
    fn start_run(&self) -> DriverRunContext<()> {
        DriverRunContext::empty()
    }
    fn get_plan_rev(&self, id: &str, rev: u64) -> Option<Arc<dyn Plan>> {
        self.store.get_plan_rev(id, rev)
    }
    fn get_run(&self, id: &str) -> Option<Arc<Run>> {
        self.store.get_run(id)
    }
    async fn run_step(&self, _run: &Run, id: &str) -> Result<Value, StepError> {
        if self.fail_on == Some(id) {
            return Err(StepError::BadArgs("boom".into()));
        }
        Ok(Value::from(id))
    }
    fn complete_step(&self, run: &Run, id: &str, result: Value, at: std::time::SystemTime) {
        self.done.lock().unwrap().push(id.to_string());
        run.complete(id, at, at, result);
    }
}

fn stored(fail_on: Option<&'static str>) -> (Stored, String) {
    let d = Stored {
        maps: two_maps().unwrap(),
        store: PlanRuns::new(),
        fail_on,
        done: Default::default(),
    };
    let steps = ["1", "2", "3"]
        .map(|t| {
            Node::Step(StepSpec {
                title: t.into(),
                ..StepSpec::default()
            })
        })
        .to_vec();
    d.store
        .add_plan(Arc::new(SequencePlan::new("p").with_nodes(steps)))
        .unwrap();
    let id = d.store.submit_run(Run::new("p", 1)).unwrap();
    (d, id)
}

#[tokio::test]
async fn do_run_runs_each_step_in_order_and_completes_it() {
    let (d, id) = stored(None);
    assert_eq!(d.do_run(&id).await, Ok(()));
    assert_eq!(*d.done.lock().unwrap(), ["1", "2", "3"]);
    assert_eq!(d.get_run(&id).unwrap().completed().len(), 3);
}

#[tokio::test]
async fn do_run_fails_the_run_at_a_failing_step_and_goes_no_further() {
    let (d, id) = stored(Some("2"));
    assert_eq!(d.do_run(&id).await, Ok(()));
    assert_eq!(*d.done.lock().unwrap(), ["1"]);
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    assert_eq!(run.failure().unwrap().step_id, "2");
}

#[tokio::test]
async fn the_default_run_step_answers_unsupported() {
    let bare = Bare(two_maps().unwrap());
    assert!(matches!(
        bare.run_step(&Run::new("p", 1), "1").await,
        Err(StepError::Unsupported("run_step"))
    ));
}
