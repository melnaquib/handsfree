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

/// A driver with a plan store whose `run_step` is filled in, to see the loop.
struct Stored {
    maps: StepSet<()>,
    store: PlanRuns,
    fail_on: Option<&'static str>,
    done: std::sync::Mutex<Vec<String>>,
    delays: (Option<u64>, Option<u64>),
    inited: std::sync::Mutex<Vec<String>>,
    /// What every condition evaluates to.
    cond: bool,
    /// What every expression evaluates to, when set (it beats `cond`), and what step `2` gives
    /// back: the value that picks its branch.
    value: Option<Value>,
    /// The variables each stage's conditions were given.
    seen_vars: std::sync::Mutex<Vec<Arc<VarMap>>>,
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
    fn init_run(&self, run_id: &str) {
        self.inited.lock().unwrap().push(run_id.to_string());
    }
    fn pre_delay_setting(&self) -> Option<u64> {
        self.delays.0
    }
    fn post_delay_setting(&self) -> Option<u64> {
        self.delays.1
    }
    fn set_vars(&self, _run_id: &str, results: Arc<VarMap>) {
        self.seen_vars.lock().unwrap().push(results);
    }
    fn eval_expr(&self, _run_id: &str, _expr: &hf_core::Expr) -> Result<Value, StepError> {
        Ok(self.value.clone().unwrap_or(Value::Bool(self.cond)))
    }
    /// Stands in for the client's tool call and the middleware: records the result on the run.
    async fn run_step(&self, run: &Run, id: &str) -> Result<ToolResult, StepError> {
        if self.fail_on == Some(id) {
            return Err(StepError::BadArgs("boom".into()));
        }
        self.done.lock().unwrap().push(id.to_string());
        let now = std::time::SystemTime::now();
        let out = match &self.value {
            Some(v) if id == "2" => v.clone(),
            _ => Value::from(id),
        };
        run.complete(id, now, now, out.clone());
        Ok(ToolResult::new(out, now))
    }
}

fn cond() -> hf_core::Expr {
    hf_core::Expr {
        scheme: "cel".into(),
        kind: "bool".into(),
        body: "true".into(),
    }
}

fn steps3(spec: impl Fn(&str) -> StepSpec) -> Vec<StepSpec> {
    ["1", "2", "3"].map(|t| spec(t)).to_vec()
}

fn stored_with(
    fail_on: Option<&'static str>,
    plan: Arc<dyn Plan>,
    delays: (Option<u64>, Option<u64>),
) -> (Stored, String) {
    let d = Stored {
        maps: two_maps().unwrap(),
        store: PlanRuns::new(),
        fail_on,
        done: Default::default(),
        delays,
        inited: Default::default(),
        cond: true,
        value: None,
        seen_vars: Default::default(),
    };
    d.store.add_plan(plan).unwrap();
    let id = d.store.submit_run(Run::new("p", 1)).unwrap();
    (d, id)
}

fn stored(fail_on: Option<&'static str>) -> (Stored, String) {
    let nodes = steps3(|t| StepSpec {
        title: t.into(),
        ..StepSpec::default()
    });
    let plan = SequencePlan::new("p").with_steps(nodes).with_delays(0, 0);
    stored_with(fail_on, Arc::new(plan), (None, None))
}

#[tokio::test]
async fn do_run_runs_each_step_in_order_and_completes_it() {
    let (d, id) = stored(None);
    assert_eq!(d.do_run(&id).await, Ok(()));
    assert_eq!(*d.done.lock().unwrap(), ["1", "2", "3"]);
    assert_eq!(*d.inited.lock().unwrap(), std::slice::from_ref(&id));
    let done = d.get_run(&id).unwrap().completed();
    assert_eq!(done.len(), 3);
    assert_eq!(done["2"].value, "2");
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
async fn the_values_of_the_conditions_are_recorded_in_order_over_the_results_so_far() {
    let nodes = steps3(|t| StepSpec {
        title: t.into(),
        pre_conds: vec![cond()],
        post_conds: vec![cond(), cond()],
        ..StepSpec::default()
    });
    let plan = SequencePlan::new("p").with_steps(nodes).with_delays(0, 0);
    let (d, id) = stored_with(None, Arc::new(plan), (None, None));
    assert_eq!(d.do_run(&id).await, Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.pre_conds("1"), Some(vec![true]));
    assert_eq!(run.post_conds("3"), Some(vec![true, true]));
    assert_eq!(run.pre_conds("nope"), None);
    // Each stage is given the results map as it was: the pre-conditions of step 2 saw step 1 and
    // not step 2, its post-conditions saw both.
    let seen = d.seen_vars.lock().unwrap();
    assert_eq!(seen.len(), 6);
    assert!(seen[2].contains_key("1") && !seen[2].contains_key("2"));
    assert!(seen[3].contains_key("2"));
}

#[tokio::test(start_paused = true)]
async fn a_false_pre_condition_skips_the_step_without_waiting() {
    let nodes = steps3(|t| StepSpec {
        title: t.into(),
        pre_conds: vec![cond()],
        ..StepSpec::default()
    });
    // The plan's default delays are 3 s each.
    let plan = SequencePlan::new("p").with_steps(nodes);
    let (mut d, id) = stored_with(None, Arc::new(plan), (None, None));
    d.cond = false;
    let t0 = tokio::time::Instant::now();
    assert_eq!(d.do_run(&id).await, Ok(()));
    assert!(t0.elapsed() < std::time::Duration::from_secs(1));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.skipped().len(), 3);
    assert!(run.completed().is_empty());
    assert_eq!(run.ended(), None);
}

#[tokio::test]
async fn a_false_post_condition_fails_the_run_unless_the_step_warns() {
    let nodes = |warn| {
        steps3(move |t| StepSpec {
            title: t.into(),
            post_conds: vec![cond()],
            warn_on_fail: warn,
            ..StepSpec::default()
        })
    };
    let strict = SequencePlan::new("p")
        .with_steps(nodes(false))
        .with_delays(0, 0);
    let (mut d, id) = stored_with(None, Arc::new(strict), (None, None));
    d.cond = false;
    assert_eq!(d.do_run(&id).await, Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    assert_eq!(*d.done.lock().unwrap(), ["1"]);
    assert_eq!(run.completed().len(), 1);

    let lax = SequencePlan::new("p")
        .with_steps(nodes(true))
        .with_delays(0, 0);
    let (mut d, id) = stored_with(None, Arc::new(lax), (None, None));
    d.cond = false;
    assert_eq!(d.do_run(&id).await, Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), None);
    assert_eq!(run.completed().len(), 3);
    assert_eq!(run.warnings().len(), 3);
}

/// Steps 1 and 3 around step 2, which has branches: branch 1 has step `2-1,1`, branch 2 has `2-2,1`.
fn branch_plan(delays: bool) -> SequencePlan {
    let step = |t: &str| StepSpec {
        title: t.into(),
        ..StepSpec::default()
    };
    let branch = StepSpec {
        branches: vec![vec![step("then")], vec![step("else")]],
        ..StepSpec::default()
    };
    let plan = SequencePlan::new("p").with_steps(vec![step("before"), branch, step("after")]);
    if delays {
        plan
    } else {
        plan.with_delays(0, 0)
    }
}

async fn run_branch(value: Value) -> (Stored, String) {
    let (mut d, id) = stored_with(None, Arc::new(branch_plan(false)), (None, None));
    d.value = Some(value);
    assert_eq!(d.do_run(&id).await, Ok(()));
    (d, id)
}

#[tokio::test]
async fn a_steps_result_picks_its_branch_and_a_bool_is_1_or_2() {
    for (value, taken) in [
        (json!(true), "2-1,1"),
        (json!(1), "2-1,1"),
        (json!(false), "2-2,1"),
        (json!(2), "2-2,1"),
    ] {
        let (d, id) = run_branch(value.clone()).await;
        assert_eq!(*d.done.lock().unwrap(), ["1", "2", taken, "3"], "{value}");
        let run = d.get_run(&id).unwrap();
        assert_eq!(run.ended(), None);
        assert_eq!(run.branches()["2"], if taken == "2-1,1" { 1 } else { 2 });
    }
}

#[tokio::test]
async fn a_branch_that_does_not_exist_warns_and_no_branch_goes() {
    for value in [json!(3), json!(0), json!(-1), json!(99999999999u64)] {
        let (d, id) = run_branch(value.clone()).await;
        assert_eq!(*d.done.lock().unwrap(), ["1", "2", "3"], "{value}");
        let run = d.get_run(&id).unwrap();
        assert!(
            run.warnings()
                .iter()
                .any(|w| w.step_id == "2" && w.message.contains("does not exist")),
            "{value}"
        );
        assert_eq!(run.ended(), None);
    }
}

#[tokio::test]
async fn a_result_that_is_not_a_whole_number_or_a_bool_fails_the_run() {
    for value in [json!("then"), json!(1.5), json!(null), json!([1])] {
        let (d, id) = run_branch(value.clone()).await;
        assert_eq!(*d.done.lock().unwrap(), ["1", "2"], "{value}");
        let run = d.get_run(&id).unwrap();
        assert_eq!(run.ended(), Some(RunEnd::Failure), "{value}");
        assert_eq!(run.failure().unwrap().step_id, "2");
    }
}

#[tokio::test]
async fn a_step_with_branches_sees_the_results_so_far() {
    let (mut d, id) = stored_with(None, Arc::new(branch_plan(true)), (Some(0), Some(0)));
    d.value = Some(json!(1));
    assert_eq!(d.do_run(&id).await, Ok(()));
    // The engine was given the results before step 2 ran.
    let seen = d.seen_vars.lock().unwrap();
    assert!(seen
        .iter()
        .any(|v| v.contains_key("1") && !v.contains_key("2-1,1")));
    // A result that is an object with a `value` member picks by that member.
    let (mut d, id) = stored_with(None, Arc::new(branch_plan(false)), (None, None));
    d.value = Some(json!({"value": 2, "other": true}));
    assert_eq!(d.do_run(&id).await, Ok(()));
    assert_eq!(*d.done.lock().unwrap(), ["1", "2", "2-2,1", "3"]);
}

/// The virtual time a run of three steps takes.
async fn run_time(plan: SequencePlan, delays: (Option<u64>, Option<u64>)) -> std::time::Duration {
    let (d, id) = stored_with(None, Arc::new(plan), delays);
    let t0 = tokio::time::Instant::now();
    assert_eq!(d.do_run(&id).await, Ok(()));
    t0.elapsed()
}

#[tokio::test(start_paused = true)]
async fn the_waits_are_settings_then_step_then_plan() {
    let secs = std::time::Duration::from_secs;
    let plain = |t: &str| StepSpec {
        title: t.into(),
        ..StepSpec::default()
    };
    // The plan's default: 3 s before and 3 s after each of three steps.
    let plan = SequencePlan::new("p").with_steps(steps3(plain));
    assert_eq!(run_time(plan.clone(), (None, None)).await, secs(18));
    // The plan's own values.
    let plan2 = plan.clone().with_delays(1000, 0);
    assert_eq!(run_time(plan2, (None, None)).await, secs(3));
    let plan3 = SequencePlan::new("p")
        .with_steps(steps3(plain))
        .with_delays(500, 0);
    assert_eq!(
        run_time(plan3.clone(), (None, None)).await,
        std::time::Duration::from_millis(1500)
    );
    // The settings beat both.
    assert_eq!(
        run_time(plan3, (Some(100), Some(100))).await,
        std::time::Duration::from_millis(600)
    );
    assert_eq!(run_time(plan, (Some(0), Some(0))).await, secs(0));
}

#[tokio::test(start_paused = true)]
async fn the_pre_delay_runs_while_the_conditions_are_evaluated() {
    // Conditions are instant here, so the run takes the pre-delay once, not more.
    let nodes = steps3(|t| StepSpec {
        title: t.into(),
        pre_conds: vec![cond(), cond()],
        ..StepSpec::default()
    });
    let plan = SequencePlan::new("p")
        .with_steps(nodes)
        .with_delays(2000, 0);
    assert_eq!(
        run_time(plan, (None, None)).await,
        std::time::Duration::from_secs(6)
    );
}

#[tokio::test]
async fn the_default_run_step_answers_unsupported() {
    let bare = Bare(two_maps().unwrap());
    assert!(matches!(
        bare.run_step(&Run::new("p", 1), "1").await,
        Err(StepError::Unsupported("run_step"))
    ));
}
