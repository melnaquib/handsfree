#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::{BuildError, StepResult, StepSet};
use serde_json::json;
use std::sync::Mutex;

fn pair(_: Option<&str>, _: Value) -> StepResult {
    Ok(json!({ "ids": ["a", "b"], "n": 2 }))
}
fn echo(target: Option<&str>, args: Value) -> StepResult {
    Ok(json!({ "target": target, "args": args }))
}
fn boom(_: Option<&str>, _: Value) -> StepResult {
    Err(StepError::Unsupported("boom"))
}

struct Seq {
    steps: StepSet<()>,
    log: Mutex<Vec<String>>,
    mode: ApprovalMode,
}
impl Seq {
    fn new() -> Result<Self, BuildError> {
        let mut steps = StepSet::new("t");
        steps.add_read("pair", pair)?;
        steps.add_act("echo", echo)?;
        steps.add_act("boom", boom)?;
        Ok(Self {
            steps,
            log: Mutex::new(vec![]),
            mode: ApprovalMode::AtStart,
        })
    }
}
impl Driver for Seq {
    type Run = ();
    fn steps(&self) -> &StepSet<()> {
        &self.steps
    }
    fn start_run(&self) -> DriverRunContext<()> {
        DriverRunContext::empty()
    }
    fn sequence_approval(&self) -> ApprovalMode {
        self.mode
    }
    async fn begin_plan(
        &self,
        _: &DriverRunContext<()>,
        s: &[Call],
        m: ApprovalMode,
    ) -> Result<(), StepError> {
        self.log
            .lock()
            .unwrap()
            .push(format!("begin {} {m:?}", s.len()));
        Ok(())
    }
    fn before_call(&self, _: &DriverRunContext<()>, _: &Call, refs: bool) {
        self.log.lock().unwrap().push(format!("refs {refs}"));
    }
    fn end_plan(&self, _: &DriverRunContext<()>) {
        self.log.lock().unwrap().push("end".into());
    }
}

fn call(step: &str, target: Option<&str>, args: Value) -> Call {
    Call {
        step: step.into(),
        target: target.map(Into::into),
        args,
    }
}

#[test]
fn the_modes_are_ordered_from_the_loosest_to_the_strictest() {
    use ApprovalMode::{AtStart, None, PerStep, PerStepAct};
    assert!(None < AtStart && AtStart < PerStepAct && PerStepAct < PerStep);
    assert_eq!(AtStart.tighten(Some(PerStepAct)), PerStepAct);
    assert_eq!(PerStep.tighten(Some(None)), PerStep);
    assert_eq!(
        serde_json::to_string(&PerStepAct).unwrap(),
        "\"per_step_act\""
    );
    assert_eq!(serde_json::to_string(&PerStep).unwrap(), "\"per_step\"");
}

#[tokio::test]
async fn a_later_step_uses_a_field_of_an_earlier_result() {
    let d = Seq::new().unwrap();
    let out = run_sequence(
        &d,
        &d.start_run(),
        &[
            call("pair", None, Value::Null),
            call(
                "echo",
                Some("$call[0].ids[1]"),
                json!({ "count": "$call[0].n" }),
            ),
        ],
        None,
    )
    .await
    .unwrap();
    assert_eq!(out[1], json!({ "target": "b", "args": { "count": 2 } }));
    assert_eq!(
        *d.log.lock().unwrap(),
        ["begin 2 AtStart", "refs false", "refs true", "end"]
    );
}

#[tokio::test]
async fn bad_references_and_unknown_ops_fail_before_anything_runs() {
    let d = Seq::new().unwrap();
    for calls in [
        vec![call("echo", Some("$call[0]"), Value::Null)],
        vec![call("nope", None, Value::Null)],
        vec![
            call("pair", None, Value::Null),
            call("echo", Some("$call[0].zip"), Value::Null),
        ],
    ] {
        let e = run_sequence(&d, &d.start_run(), &calls, None).await;
        assert!(e.is_err());
    }
    // The last case fails at run time (nothing at the path), the others before any call.
    let e = run_sequence(&d, &d.start_run(), &[call("nope", None, Value::Null)], None)
        .await
        .unwrap_err();
    assert!(e.done.is_empty() && matches!(e.error, StepError::UnknownStep(_)));
}

#[tokio::test]
async fn the_first_failure_stops_the_sequence_and_keeps_earlier_results() {
    let d = Seq::new().unwrap();
    let e = run_sequence(
        &d,
        &d.start_run(),
        &[
            call("pair", None, Value::Null),
            call("boom", None, Value::Null),
            call("pair", None, Value::Null),
        ],
        None,
    )
    .await
    .unwrap_err();
    assert_eq!((e.call, e.step.as_str(), e.done.len()), (1, "boom", 1));
    assert_eq!(d.log.lock().unwrap().last().unwrap(), "end");
}

#[tokio::test]
async fn the_plan_ends_even_when_a_step_panics() {
    fn bang(_: Option<&str>, _: Value) -> StepResult {
        panic!("step panicked")
    }
    let mut d = Seq::new().unwrap();
    d.steps.add_act("bang", bang).unwrap();
    let d = std::sync::Arc::new(d);
    let task = {
        let d = std::sync::Arc::clone(&d);
        tokio::spawn(async move {
            run_sequence(
                &*d,
                &d.start_run(),
                &[call("bang", None, Value::Null)],
                None,
            )
            .await
        })
    };
    assert!(task.await.unwrap_err().is_panic());
    assert_eq!(d.log.lock().unwrap().last().unwrap(), "end");
}

#[tokio::test]
async fn the_driver_is_told_which_steps_take_values_from_results() {
    let d = Seq::new().unwrap();
    run_sequence(
        &d,
        &d.start_run(),
        &[
            call("pair", None, Value::Null),
            call("echo", Some("$call[0].ids[0]"), Value::Null),
            call("echo", Some("x"), Value::Null),
        ],
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        *d.log.lock().unwrap(),
        [
            "begin 3 AtStart",
            "refs false",
            "refs true",
            "refs false",
            "end"
        ]
    );
}

#[tokio::test]
async fn a_call_can_tighten_the_mode_but_not_loosen_it() {
    let mut d = Seq::new().unwrap();
    d.mode = ApprovalMode::AtStart;
    async fn run(d: &Seq, r: Option<ApprovalMode>) -> String {
        d.log.lock().unwrap().clear();
        run_sequence(d, &d.start_run(), &[], r).await.unwrap();
        d.log.lock().unwrap()[0].clone()
    }
    assert_eq!(
        run(&d, Some(ApprovalMode::PerStep)).await,
        "begin 0 PerStep"
    );
    assert_eq!(run(&d, Some(ApprovalMode::None)).await, "begin 0 AtStart");
    assert_eq!(run(&d, None).await, "begin 0 AtStart");
}

#[test]
fn settings_modes_convert_to_the_mode_with_the_same_name() {
    use hf_config::SequenceApproval as S;
    for s in [S::None, S::AtStart, S::PerStepAct, S::PerStep] {
        let mode = ApprovalMode::from(s);
        let a = serde_json::to_value(s).unwrap();
        let b = serde_json::to_value(mode).unwrap();
        assert_eq!(a, b, "{s:?}");
    }
    assert_eq!(ApprovalMode::from(S::default()), ApprovalMode::default());
}
