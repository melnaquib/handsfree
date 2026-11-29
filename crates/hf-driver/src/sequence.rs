//! Running a list of ops one after another: [`run_sequence`]. This is the thin entry a plan
//! delivered as a sequence goes through. It looks ops up by name and calls them; every op still
//! enforces its own policy, so a sequence can never do what the single ops could not.
//!
//! A string in a step's `target` or `args` that is exactly `$op[N]` plus an optional path
//! (`$op[0].matches[1].id`) is replaced by that field of the result of step `N`, which must be an
//! earlier step. There is no other templating, so a literal text that starts with `$op[` cannot be
//! passed. Reference syntax and forward references are checked before anything runs; a path that
//! turns out to be missing is found when its step runs, after the earlier steps have acted.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::OpError;
use crate::{Driver, DriverRunContext};

/// How a sequence is approved. Ordered from loosest to strictest, so a caller can tighten the
/// configured mode ([`ApprovalMode::tighten`]) but never loosen it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalMode {
    /// The sequence asks nothing of its own, and ops whose rule is "ask" count as granted.
    /// Rules that always ask (passwords, approval ops) and denials still apply.
    None,
    /// The human approves the whole plan once, up front; ops whose rule is "ask" then run.
    #[default]
    AtStart,
    /// Every act step asks as it would on its own; read steps ask nothing.
    PerStepAct,
    /// Every step asks as it would on its own.
    PerStep,
}

impl ApprovalMode {
    /// The stricter of `self` and what a caller asked for.
    #[must_use]
    pub fn tighten(self, requested: Option<Self>) -> Self {
        requested.map_or(self, |r| r.max(self))
    }
}

/// One step of a sequence.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Step {
    /// The op's name (or `list_windows` / `search` for discovery).
    pub op: String,
    /// The target id (for `search`, the selector); may be a `$op[N]` reference.
    #[serde(default)]
    pub target: Option<String>,
    /// The arguments; strings in them may be `$op[N]` references.
    #[serde(default)]
    pub args: Value,
}

/// A sequence stopped at `step`; `done` holds the results before it.
#[derive(Debug, thiserror::Error)]
#[error("step {step} ({op}) failed: {error}")]
pub struct SequenceError {
    /// Index of the failing step.
    pub step: usize,
    /// Its op name.
    pub op: String,
    /// Why it failed.
    pub error: OpError,
    /// The results of the steps before it.
    pub done: Vec<Value>,
}

/// Runs the steps in order and returns each result. Unknown ops and bad references are found
/// before anything runs. The first failing step ends the sequence.
///
/// `requested` may only tighten the driver's configured [`Driver::sequence_approval`].
///
/// # Errors
/// The first failing step, with the results of the steps before it.
pub fn run_sequence<D: Driver>(
    driver: &D,
    ctx: &DriverRunContext<D::Run>,
    steps: &[Step],
    requested: Option<ApprovalMode>,
) -> Result<Vec<Value>, SequenceError> {
    let fail = |step: usize, error: OpError, done: Vec<Value>| SequenceError {
        step,
        op: steps.get(step).map(|s| s.op.clone()).unwrap_or_default(),
        error,
        done,
    };
    for (i, s) in steps.iter().enumerate() {
        check_step(driver, i, s).map_err(|e| fail(i, e, Vec::new()))?;
    }
    let mode = driver.sequence_approval().tighten(requested);
    // Ends the plan however this function is left, a panic in a step included.
    let _end = EndPlan { driver, ctx };
    driver
        .begin_plan(ctx, steps, mode)
        .map_err(|e| fail(0, e, Vec::new()))?;
    let mut done: Vec<Value> = Vec::new();
    let mut failure = None;
    for (i, step) in steps.iter().enumerate() {
        driver.before_step(ctx, step, has_refs(step));
        match run_step(driver, ctx, step, &done) {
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

/// Whether a step takes any value from an earlier result.
fn has_refs(step: &Step) -> bool {
    let mut refs = Vec::new();
    collect_refs(step.target.as_deref().map(Value::from).as_ref(), &mut refs);
    collect_refs(Some(&step.args), &mut refs);
    !refs.is_empty()
}

fn check_step<D: Driver>(driver: &D, index: usize, step: &Step) -> Result<(), OpError> {
    let caps = driver.driver_caps();
    let known = driver.ops().find(&step.op).is_some()
        || (step.op == "list_windows" && caps.discovery.list_windows)
        || (step.op == "search" && caps.discovery.search);
    if !known {
        return Err(OpError::UnknownOp(step.op.clone()));
    }
    let mut refs = Vec::new();
    collect_refs(step.target.as_deref().map(Value::from).as_ref(), &mut refs);
    collect_refs(Some(&step.args), &mut refs);
    for r in refs {
        let (n, _) = parse_ref(&r)?;
        if n >= index {
            return Err(OpError::BadArgs(format!(
                "{r} refers to step {n}, which does not run before step {index}"
            )));
        }
    }
    Ok(())
}

fn run_step<D: Driver>(
    driver: &D,
    ctx: &DriverRunContext<D::Run>,
    step: &Step,
    done: &[Value],
) -> Result<Value, OpError> {
    let args = substitute(&step.args, done)?;
    let target = match &step.target {
        None => None,
        Some(t) => match substitute(&Value::from(t.as_str()), done)? {
            Value::String(s) => Some(s),
            Value::Number(n) => Some(n.to_string()),
            other => return Err(OpError::BadTarget(format!("not an id: {other}"))),
        },
    };
    if let Some((_, op)) = driver.ops().find(&step.op) {
        return op(target.as_deref(), args, Some(ctx));
    }
    match step.op.as_str() {
        "list_windows" => driver.list_windows(ctx, args),
        "search" => driver.search(ctx, target.as_deref().ok_or(OpError::MissingTarget)?, args),
        other => Err(OpError::UnknownOp(other.to_string())),
    }
}

fn collect_refs(v: Option<&Value>, out: &mut Vec<String>) {
    match v {
        Some(Value::String(s)) if s.starts_with("$op[") => out.push(s.clone()),
        Some(Value::Array(a)) => a.iter().for_each(|x| collect_refs(Some(x), out)),
        Some(Value::Object(m)) => m.values().for_each(|x| collect_refs(Some(x), out)),
        _ => {}
    }
}

/// `$op[N]` and a path: `.key` or `[index]` segments.
fn parse_ref(text: &str) -> Result<(usize, Vec<Seg>), OpError> {
    let bad = || OpError::BadArgs(format!("bad reference {text}"));
    let rest = text.strip_prefix("$op[").ok_or_else(bad)?;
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

fn substitute(v: &Value, done: &[Value]) -> Result<Value, OpError> {
    match v {
        Value::String(s) if s.starts_with("$op[") => {
            let (n, path) = parse_ref(s)?;
            let mut cur = done.get(n).ok_or_else(|| {
                OpError::BadArgs(format!("{s} refers to a step that has not run"))
            })?;
            for seg in &path {
                cur = match seg {
                    Seg::Key(k) => cur.get(k.as_str()),
                    Seg::Index(i) => cur.get(*i),
                }
                .ok_or_else(|| OpError::BadArgs(format!("{s}: nothing at that path")))?;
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
            .collect::<Result<_, OpError>>()
            .map(Value::Object),
        other => Ok(other.clone()),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::{BuildError, OpResult, OpSet};
    use serde_json::json;
    use std::sync::Mutex;

    fn pair(_: Option<&str>, _: Value) -> OpResult {
        Ok(json!({ "ids": ["a", "b"], "n": 2 }))
    }
    fn echo(target: Option<&str>, args: Value) -> OpResult {
        Ok(json!({ "target": target, "args": args }))
    }
    fn boom(_: Option<&str>, _: Value) -> OpResult {
        Err(OpError::Unsupported("boom"))
    }

    struct Seq {
        ops: OpSet<()>,
        log: Mutex<Vec<String>>,
        mode: ApprovalMode,
    }
    impl Seq {
        fn new() -> Result<Self, BuildError> {
            let mut ops = OpSet::new("t");
            ops.add_read("pair", pair)?;
            ops.add_act("echo", echo)?;
            ops.add_act("boom", boom)?;
            Ok(Self {
                ops,
                log: Mutex::new(vec![]),
                mode: ApprovalMode::AtStart,
            })
        }
    }
    impl Driver for Seq {
        type Run = ();
        fn ops(&self) -> &OpSet<()> {
            &self.ops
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
            s: &[Step],
            m: ApprovalMode,
        ) -> Result<(), OpError> {
            self.log
                .lock()
                .unwrap()
                .push(format!("begin {} {m:?}", s.len()));
            Ok(())
        }
        fn before_step(&self, _: &DriverRunContext<()>, _: &Step, refs: bool) {
            self.log.lock().unwrap().push(format!("refs {refs}"));
        }
        fn end_plan(&self, _: &DriverRunContext<()>) {
            self.log.lock().unwrap().push("end".into());
        }
    }

    fn step(op: &str, target: Option<&str>, args: Value) -> Step {
        Step {
            op: op.into(),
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
                step("pair", None, Value::Null),
                step(
                    "echo",
                    Some("$op[0].ids[1]"),
                    json!({ "count": "$op[0].n" }),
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
        for steps in [
            vec![step("echo", Some("$op[0]"), Value::Null)],
            vec![step("nope", None, Value::Null)],
            vec![
                step("pair", None, Value::Null),
                step("echo", Some("$op[0].zip"), Value::Null),
            ],
        ] {
            let e = run_sequence(&d, &d.start_run(), &steps, None);
            assert!(e.is_err());
        }
        // The last case fails at run time (nothing at the path), the others before any step.
        let e =
            run_sequence(&d, &d.start_run(), &[step("nope", None, Value::Null)], None).unwrap_err();
        assert!(e.done.is_empty() && matches!(e.error, OpError::UnknownOp(_)));
    }

    #[test]
    fn the_first_failure_stops_the_sequence_and_keeps_earlier_results() {
        let d = Seq::new().unwrap();
        let e = run_sequence(
            &d,
            &d.start_run(),
            &[
                step("pair", None, Value::Null),
                step("boom", None, Value::Null),
                step("pair", None, Value::Null),
            ],
            None,
        )
        .unwrap_err();
        assert_eq!((e.step, e.op.as_str(), e.done.len()), (1, "boom", 1));
        assert_eq!(d.log.lock().unwrap().last().unwrap(), "end");
    }

    #[test]
    fn the_plan_ends_even_when_a_step_panics() {
        fn bang(_: Option<&str>, _: Value) -> OpResult {
            panic!("op panicked")
        }
        let mut d = Seq::new().unwrap();
        d.ops.add_act("bang", bang).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_sequence(&d, &d.start_run(), &[step("bang", None, Value::Null)], None)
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
                step("pair", None, Value::Null),
                step("echo", Some("$op[0].ids[0]"), Value::Null),
                step("echo", Some("x"), Value::Null),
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
