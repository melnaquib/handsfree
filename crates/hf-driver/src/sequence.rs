//! Running a list of steps one after another: [`run_sequence`]. This is the thin entry a plan
//! delivered as a sequence goes through. It looks steps up by name and calls them; every step still
//! enforces its own policy, so a sequence can never do what the single steps could not.
//!
//! A string in a call's `target` or `args` that is exactly `$call[N]` plus an optional path
//! (`$call[0].matches[1].id`) is replaced by that field of the result of call `N`, which must be an
//! earlier call. There is no other templating, so a literal text that starts with `$call[` cannot be
//! passed. Reference syntax and forward references are checked before anything runs; a path that
//! turns out to be missing is found when its call runs, after the earlier calls have acted.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::StepError;
use crate::{Driver, DriverRunContext};

/// How a sequence is approved. Ordered from loosest to strictest, so a caller can tighten the
/// configured mode ([`ApprovalMode::tighten`]) but never loosen it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalMode {
    /// The sequence asks nothing of its own, and steps whose rule is "ask" count as granted.
    /// Rules that always ask (passwords, approval steps) and denials still apply.
    None,
    /// The human approves the whole plan once, up front; steps whose rule is "ask" then run.
    #[default]
    AtStart,
    /// Every act call asks as it would on its own; read calls ask nothing.
    PerStepAct,
    /// Every call asks as it would on its own.
    PerStep,
}

impl ApprovalMode {
    /// The stricter of `self` and what a caller asked for.
    #[must_use]
    pub fn tighten(self, requested: Option<Self>) -> Self {
        requested.map_or(self, |r| r.max(self))
    }
}

/// One call of a sequence.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Call {
    /// The step's name (or `list_windows` / `search` for discovery).
    pub step: String,
    /// The target id (for `search`, the selector); may be a `$call[N]` reference.
    #[serde(default)]
    pub target: Option<String>,
    /// The arguments; strings in them may be `$call[N]` references.
    #[serde(default)]
    pub args: Value,
}

/// A sequence stopped at `call`; `done` holds the results before it.
#[derive(Debug, thiserror::Error)]
#[error("call {call} ({step}) failed: {error}")]
pub struct SequenceError {
    /// Index of the failing call.
    pub call: usize,
    /// Its step name.
    pub step: String,
    /// Why it failed.
    pub error: StepError,
    /// The results of the calls before it.
    pub done: Vec<Value>,
}

/// Runs the calls in order and returns each result. Unknown steps and bad references are found
/// before anything runs. The first failing call ends the sequence.
///
/// `requested` may only tighten the driver's configured [`Driver::sequence_approval`].
///
/// # Errors
/// The first failing call, with the results of the calls before it.
pub fn run_sequence<D: Driver>(
    driver: &D,
    ctx: &DriverRunContext<D::Run>,
    calls: &[Call],
    requested: Option<ApprovalMode>,
) -> Result<Vec<Value>, SequenceError> {
    let fail = |call: usize, error: StepError, done: Vec<Value>| SequenceError {
        call,
        step: calls.get(call).map(|s| s.step.clone()).unwrap_or_default(),
        error,
        done,
    };
    for (i, s) in calls.iter().enumerate() {
        check_step(driver, i, s).map_err(|e| fail(i, e, Vec::new()))?;
    }
    let mode = driver.sequence_approval().tighten(requested);
    // Ends the plan however this function is left, a panic in a call included.
    let _end = EndPlan { driver, ctx };
    driver
        .begin_plan(ctx, calls, mode)
        .map_err(|e| fail(0, e, Vec::new()))?;
    let mut done: Vec<Value> = Vec::new();
    let mut failure = None;
    for (i, call) in calls.iter().enumerate() {
        driver.before_call(ctx, call, has_refs(call));
        match run_step(driver, ctx, call, &done) {
            Ok(v) => done.push(v),
            Err(e) => {
                failure = Some((i, e));
                break;
            }
        }
    }
    match failure {
        Some((i, e)) => Err(fail(i, e, done)),
        None => Ok(done),
    }
}

/// Calls [`Driver::end_plan`] when dropped.
struct EndPlan<'a, D: Driver> {
    driver: &'a D,
    ctx: &'a DriverRunContext<D::Run>,
}

impl<D: Driver> Drop for EndPlan<'_, D> {
    fn drop(&mut self) {
        self.driver.end_plan(self.ctx);
    }
}

/// Whether a call takes any value from an earlier result.
fn has_refs(call: &Call) -> bool {
    let mut refs = Vec::new();
    collect_refs(call.target.as_deref().map(Value::from).as_ref(), &mut refs);
    collect_refs(Some(&call.args), &mut refs);
    !refs.is_empty()
}

fn check_step<D: Driver>(driver: &D, index: usize, call: &Call) -> Result<(), StepError> {
    let caps = driver.driver_caps();
    let known = driver.steps().find(&call.step).is_some()
        || (call.step == "list_windows" && caps.discovery.list_windows)
        || (call.step == "search" && caps.discovery.search);
    if !known {
        return Err(StepError::UnknownStep(call.step.clone()));
    }
    let mut refs = Vec::new();
    collect_refs(call.target.as_deref().map(Value::from).as_ref(), &mut refs);
    collect_refs(Some(&call.args), &mut refs);
    for r in refs {
        let (n, _) = parse_ref(&r)?;
        if n >= index {
            return Err(StepError::BadArgs(format!(
                "{r} refers to call {n}, which does not run before call {index}"
            )));
        }
    }
    Ok(())
}

fn run_step<D: Driver>(
    driver: &D,
    ctx: &DriverRunContext<D::Run>,
    call: &Call,
    done: &[Value],
) -> Result<Value, StepError> {
    let args = substitute(&call.args, done)?;
    let target = match &call.target {
        None => None,
        Some(t) => match substitute(&Value::from(t.as_str()), done)? {
            Value::String(s) => Some(s),
            Value::Number(n) => Some(n.to_string()),
            other => return Err(StepError::BadTarget(format!("not an id: {other}"))),
        },
    };
    if let Some((_, step)) = driver.steps().find(&call.step) {
        return step(target.as_deref(), args, Some(ctx));
    }
    match call.step.as_str() {
        "list_windows" => driver.list_windows(ctx, args),
        "search" => driver.search(
            ctx,
            target.as_deref().ok_or(StepError::MissingTarget)?,
            args,
        ),
        other => Err(StepError::UnknownStep(other.to_string())),
    }
}

fn collect_refs(v: Option<&Value>, out: &mut Vec<String>) {
    match v {
        Some(Value::String(s)) if s.starts_with("$call[") => out.push(s.clone()),
        Some(Value::Array(a)) => a.iter().for_each(|x| collect_refs(Some(x), out)),
        Some(Value::Object(m)) => m.values().for_each(|x| collect_refs(Some(x), out)),
        _ => {}
    }
}

/// `$call[N]` and a path: `.key` or `[index]` segments.
fn parse_ref(text: &str) -> Result<(usize, Vec<Seg>), StepError> {
    let bad = || StepError::BadArgs(format!("bad reference {text}"));
    let rest = text.strip_prefix("$call[").ok_or_else(bad)?;
    let (n, mut rest) = rest.split_once(']').ok_or_else(bad)?;
    let n: usize = n.parse().map_err(|_| bad())?;
    let mut path = Vec::new();
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            let end = r.find(['.', '[']).unwrap_or(r.len());
            if end == 0 {
                return Err(bad());
            }
            path.push(Seg::Key(r[..end].to_string()));
            rest = &r[end..];
        } else if let Some(r) = rest.strip_prefix('[') {
            let (i, r) = r.split_once(']').ok_or_else(bad)?;
            path.push(Seg::Index(i.parse().map_err(|_| bad())?));
            rest = r;
        } else {
            return Err(bad());
        }
    }
    Ok((n, path))
}

enum Seg {
    Key(String),
    Index(usize),
}

fn substitute(v: &Value, done: &[Value]) -> Result<Value, StepError> {
    match v {
        Value::String(s) if s.starts_with("$call[") => {
            let (n, path) = parse_ref(s)?;
            let mut cur = done.get(n).ok_or_else(|| {
                StepError::BadArgs(format!("{s} refers to a call that has not run"))
            })?;
            for seg in &path {
                cur = match seg {
                    Seg::Key(k) => cur.get(k.as_str()),
                    Seg::Index(i) => cur.get(*i),
                }
                .ok_or_else(|| StepError::BadArgs(format!("{s}: nothing at that path")))?;
            }
            Ok(cur.clone())
        }
        Value::Array(a) => a
            .iter()
            .map(|x| substitute(x, done))
            .collect::<Result<_, _>>()
            .map(Value::Array),
        Value::Object(m) => m
            .iter()
            .map(|(k, x)| Ok((k.clone(), substitute(x, done)?)))
            .collect::<Result<_, StepError>>()
            .map(Value::Object),
        other => Ok(other.clone()),
    }
}

#[cfg(test)]
mod tests {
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
        fn begin_plan(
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

    #[test]
    fn a_later_step_uses_a_field_of_an_earlier_result() {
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
        .unwrap();
        assert_eq!(out[1], json!({ "target": "b", "args": { "count": 2 } }));
        assert_eq!(
            *d.log.lock().unwrap(),
            ["begin 2 AtStart", "refs false", "refs true", "end"]
        );
    }

    #[test]
    fn bad_references_and_unknown_ops_fail_before_anything_runs() {
        let d = Seq::new().unwrap();
        for calls in [
            vec![call("echo", Some("$call[0]"), Value::Null)],
            vec![call("nope", None, Value::Null)],
            vec![
                call("pair", None, Value::Null),
                call("echo", Some("$call[0].zip"), Value::Null),
            ],
        ] {
            let e = run_sequence(&d, &d.start_run(), &calls, None);
            assert!(e.is_err());
        }
        // The last case fails at run time (nothing at the path), the others before any call.
        let e =
            run_sequence(&d, &d.start_run(), &[call("nope", None, Value::Null)], None).unwrap_err();
        assert!(e.done.is_empty() && matches!(e.error, StepError::UnknownStep(_)));
    }

    #[test]
    fn the_first_failure_stops_the_sequence_and_keeps_earlier_results() {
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
        .unwrap_err();
        assert_eq!((e.call, e.step.as_str(), e.done.len()), (1, "boom", 1));
        assert_eq!(d.log.lock().unwrap().last().unwrap(), "end");
    }

    #[test]
    fn the_plan_ends_even_when_a_step_panics() {
        fn bang(_: Option<&str>, _: Value) -> StepResult {
            panic!("step panicked")
        }
        let mut d = Seq::new().unwrap();
        d.steps.add_act("bang", bang).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_sequence(&d, &d.start_run(), &[call("bang", None, Value::Null)], None)
        }));
        assert!(result.is_err());
        assert_eq!(d.log.lock().unwrap().last().unwrap(), "end");
    }

    #[test]
    fn the_driver_is_told_which_steps_take_values_from_results() {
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

    #[test]
    fn a_call_can_tighten_the_mode_but_not_loosen_it() {
        let mut d = Seq::new().unwrap();
        d.mode = ApprovalMode::AtStart;
        let run = |d: &Seq, r| {
            d.log.lock().unwrap().clear();
            run_sequence(d, &d.start_run(), &[], r).unwrap();
            d.log.lock().unwrap()[0].clone()
        };
        assert_eq!(run(&d, Some(ApprovalMode::PerStep)), "begin 0 PerStep");
        assert_eq!(run(&d, Some(ApprovalMode::None)), "begin 0 AtStart");
        assert_eq!(run(&d, None), "begin 0 AtStart");
    }
}
