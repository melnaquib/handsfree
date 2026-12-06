//! Plans and runs, as the driver's middleware sees them.
//!
//! A [`Plan`] is what a plan id names: it decides when a step may go ([`Plan::step_turn`]) and
//! evaluates the [`Expr`]s of a call ([`Plan::eval_expr`]). A [`Run`] is one execution of a plan:
//! it remembers which steps completed, when, and with what value. A driver hands them out by id,
//! see [`crate::Driver::get_plan`] and [`crate::Driver::get_run`].
//!
//! Compiles only for now: the questions marked OPEN are the owner's.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use hf_core::Expr;
use serde_json::Value;

use crate::utils::{WaitError, WaitMap};
use crate::StepError;

/// What [`Plan::eval_expr`] gives back: the value that takes the place of an argument.
///
/// OPEN: for now it is the JSON value the argument will be deserialized from (a string for the
/// kinds `element` and `window`, a boolean for `bool`, anything for `json`). It may become its
/// own type that also carries the `kind`.
pub type EvalResult = Value;

/// A plan, found by its id: the static definition. What has happened is in the [`Run`], so a
/// plan is a function of the run it is asked about, and one plan can have many runs.
///
/// The kinds (sequence, state machine, decision tree) differ in how [`Plan::next_steps`] chooses.
#[async_trait]
pub trait Plan: Send + Sync {
    /// The plan's id: what a `run_cxt` names.
    fn id(&self) -> &str;

    /// The plan's revision, a number that grows each time its definition changes. A [`Run`] names
    /// the plan id and this revision, so a run always knows which definition it followed.
    fn rev(&self) -> u64;

    /// A short human label.
    fn name(&self) -> &str;

    /// What the plan is for.
    fn descr(&self) -> &str;

    /// The step ids that may go now, given what the run has done. With a run that has done
    /// nothing, the entry steps. Empty when there is nothing left to do.
    fn next_steps(&self, run: &Run) -> Vec<String>;

    /// Conditions that must hold before the step goes: `Expr`s of kind `bool`, scheme `cel`.
    /// If one fails the step is skipped ([`Run::skip`]) and the run goes on. None by default.
    fn pre_conds(&self, step_id: &str) -> Vec<Expr> {
        let _ = step_id;
        Vec::new()
    }

    /// Conditions that must hold on what the step gave back: `Expr`s of kind `bool`, scheme `cel`.
    /// If one fails the run ends ([`Run::fail`]), unless [`Plan::warn_on_fail`] ([`Run::warn`]).
    /// None by default.
    fn post_conds(&self, step_id: &str) -> Vec<Expr> {
        let _ = step_id;
        Vec::new()
    }

    /// Whether a failure of this step only warns and the run goes on. By default a failure
    /// stops the run.
    fn warn_on_fail(&self, step_id: &str) -> bool {
        let _ = step_id;
        false
    }

    /// Awaited before a step of this plan runs, with the call's `run_cxt` as the JSON it came in.
    /// Empty for now.
    async fn step_turn(&self, run_cxt: Option<Value>);

    /// Evaluates one `Expr` of this plan, in the state of `run`.
    ///
    /// # Errors
    /// `Unsupported` unless the plan evaluates that scheme.
    async fn eval_expr(&self, expr: &Expr, run: &Run) -> Result<EvalResult, StepError>;
}

/// A plan that runs its steps one after the other, in the order given. Evaluates nothing yet.
#[derive(Debug, Clone)]
pub struct SequencePlan {
    id: String,
    rev: u64,
    name: String,
    descr: String,
    steps: Vec<String>,
    warn_on_fail: BTreeSet<String>,
}

impl SequencePlan {
    /// A plan with no steps, named after its id.
    pub fn new(id: impl Into<String>) -> Self {
        let id = id.into();
        Self {
            name: id.clone(),
            id,
            rev: 1,
            descr: String::new(),
            steps: Vec::new(),
            warn_on_fail: BTreeSet::new(),
        }
    }

    /// Sets the revision (the default is 1).
    #[must_use]
    pub fn with_rev(mut self, rev: u64) -> Self {
        self.rev = rev;
        self
    }

    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    #[must_use]
    pub fn with_descr(mut self, descr: impl Into<String>) -> Self {
        self.descr = descr.into();
        self
    }

    /// The step ids, in the order they go.
    #[must_use]
    pub fn with_steps<I, S>(mut self, steps: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.steps = steps.into_iter().map(Into::into).collect();
        self
    }

    /// Marks a step whose failure only warns.
    #[must_use]
    pub fn with_warn_on_fail(mut self, step_id: impl Into<String>) -> Self {
        self.warn_on_fail.insert(step_id.into());
        self
    }
}

#[async_trait]
impl Plan for SequencePlan {
    fn id(&self) -> &str {
        &self.id
    }

    fn rev(&self) -> u64 {
        self.rev
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn descr(&self) -> &str {
        &self.descr
    }

    /// The first step the run has not completed, none once the run has ended.
    fn next_steps(&self, run: &Run) -> Vec<String> {
        if run.ended().is_some() {
            return Vec::new();
        }
        let done = run.completed();
        let skipped = run.skipped();
        self.steps
            .iter()
            .find(|s| !done.contains_key(s.as_str()) && !skipped.contains_key(s.as_str()))
            .cloned()
            .into_iter()
            .collect()
    }

    fn warn_on_fail(&self, step_id: &str) -> bool {
        self.warn_on_fail.contains(step_id)
    }

    async fn step_turn(&self, _run_cxt: Option<Value>) {}

    async fn eval_expr(&self, _expr: &Expr, _run: &Run) -> Result<EvalResult, StepError> {
        Err(StepError::Unsupported("eval_expr"))
    }
}

/// What a completed step left behind.
#[derive(Debug, Clone, PartialEq)]
pub struct Completed {
    pub start: SystemTime,
    pub end: SystemTime,
    pub value: Value,
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// Ended by `run_end` with `success = true`.
    Success,
    /// Ended by `run_end` with `success = false`, or stopped by a step that failed.
    Failure,
    /// Ended by `run_end` without saying.
    Unspecified,
}

impl RunEnd {
    /// The end `run_end(success)` means.
    #[must_use]
    pub fn from_success(success: Option<bool>) -> Self {
        match success {
            Some(true) => RunEnd::Success,
            Some(false) => RunEnd::Failure,
            None => RunEnd::Unspecified,
        }
    }
}

/// A step that failed and what it said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFailure {
    pub step_id: String,
    pub message: String,
}

#[derive(Debug, Default)]
struct RunState {
    completed: BTreeMap<String, Completed>,
    ended: Option<RunEnd>,
    /// The step that ended the run: `run_end`, or the step whose failure stopped it.
    end_step_id: Option<String>,
    failure: Option<StepFailure>,
    /// Steps skipped because a pre-condition failed, with the condition's message.
    skipped: BTreeMap<String, String>,
    warnings: Vec<StepFailure>,
}

/// One execution of a plan, found by its id. It keeps in memory which steps completed, when and
/// with what value. A struct, not a trait: there is one kind of run. If runs ever need to be
/// stored somewhere else, the storage becomes the trait, not the run.
#[derive(Debug)]
pub struct Run {
    plan_id: String,
    plan_rev: u64,
    /// A run that has to be over before this one starts, if any.
    prerun: Option<String>,
    /// An arbitrary string that marks readiness for this specific run; none if the run has no such
    /// mark.
    waiton: Option<String>,
    state: Mutex<RunState>,
}

impl Run {
    /// A run of revision `plan_rev` of the plan `plan_id`.
    pub fn new(plan_id: impl Into<String>, plan_rev: u64) -> Self {
        Self {
            plan_id: plan_id.into(),
            plan_rev,
            prerun: None,
            waiton: None,
            state: Mutex::default(),
        }
    }

    /// Names a run that comes before this one.
    #[must_use]
    pub fn with_prerun(mut self, prerun: impl Into<String>) -> Self {
        self.prerun = Some(prerun.into());
        self
    }

    /// Sets the string that marks readiness for this run.
    #[must_use]
    pub fn with_waiton(mut self, waiton: impl Into<String>) -> Self {
        self.waiton = Some(waiton.into());
        self
    }

    /// The id of the run that comes before this one.
    #[must_use]
    pub fn prerun(&self) -> Option<&str> {
        self.prerun.as_deref()
    }

    /// The string that marks readiness for this run.
    #[must_use]
    pub fn waiton(&self) -> Option<&str> {
        self.waiton.as_deref()
    }

    /// A pre-condition of the step failed: the step is skipped and the run goes on.
    pub fn skip(&self, step_id: &str, message: impl Into<String>) {
        self.state()
            .skipped
            .insert(step_id.to_string(), message.into());
    }

    /// The skipped steps, by step id, with why.
    #[must_use]
    pub fn skipped(&self) -> BTreeMap<String, String> {
        self.state().skipped.clone()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, RunState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The id of the plan this is a run of.
    #[must_use]
    pub fn plan_id(&self) -> &str {
        &self.plan_id
    }

    /// The revision of the plan this run follows.
    #[must_use]
    pub fn plan_rev(&self) -> u64 {
        self.plan_rev
    }

    /// Records that a step finished: when it started, when it ended and what it returned.
    /// Completing a step again replaces what was recorded.
    pub fn complete(&self, step_id: &str, start: SystemTime, end: SystemTime, value: Value) {
        self.state()
            .completed
            .insert(step_id.to_string(), Completed { start, end, value });
    }

    /// The steps completed so far, by step id.
    #[must_use]
    pub fn completed(&self) -> BTreeMap<String, Completed> {
        self.state().completed.clone()
    }

    /// Ends the run, as the `run_end` step does: `end_step_id` is that step's id. The first end
    /// stays; a later one is ignored and gives `false`.
    pub fn end(&self, step_id: &str, success: Option<bool>) -> bool {
        let mut st = self.state();
        if st.end_step_id.is_some() {
            return false;
        }
        st.end_step_id = Some(step_id.to_string());
        st.ended = Some(RunEnd::from_success(success));
        true
    }

    /// A step failed and the plan does not say to go on: records it and ends the run with
    /// [`RunEnd::Failure`], that step being the end step.
    pub fn fail(&self, step_id: &str, message: impl Into<String>) {
        let mut st = self.state();
        st.failure.get_or_insert(StepFailure {
            step_id: step_id.to_string(),
            message: message.into(),
        });
        if st.end_step_id.is_none() {
            st.end_step_id = Some(step_id.to_string());
            st.ended = Some(RunEnd::Failure);
        }
    }

    /// A step failed and the plan says to go on (`warn_on_fail`): records a warning only.
    pub fn warn(&self, step_id: &str, message: impl Into<String>) {
        self.state().warnings.push(StepFailure {
            step_id: step_id.to_string(),
            message: message.into(),
        });
    }

    /// The id of the step that ended the run. If it is set the run is over.
    #[must_use]
    pub fn end_step_id(&self) -> Option<String> {
        self.state().end_step_id.clone()
    }

    /// How the run ended, none while it goes on.
    #[must_use]
    pub fn ended(&self) -> Option<RunEnd> {
        self.state().ended
    }

    /// The failure that stopped the run, if one did.
    #[must_use]
    pub fn failure(&self) -> Option<StepFailure> {
        self.state().failure.clone()
    }

    /// The failures that only warned.
    #[must_use]
    pub fn warnings(&self) -> Vec<StepFailure> {
        self.state().warnings.clone()
    }
}

/// The plans and the runs a driver knows, each in a [`WaitMap`] by id. A lookup may wait for the
/// plan or run to be added; the caller says for how long (it takes the time from the setting
/// `run.plan_max_time_secs`).
#[derive(Debug, Default)]
pub struct PlanRuns {
    plans: WaitMap<String, Arc<dyn Plan>>,
    runs: WaitMap<String, Arc<Run>>,
}

impl PlanRuns {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a plan under its own id, replacing one with that id.
    pub fn add_plan(&self, plan: Arc<dyn Plan>) {
        self.plans.insert(plan.id().to_string(), plan);
    }

    /// Adds a run under `run_id`, replacing one with that id.
    pub fn add_run(&self, run_id: impl Into<String>, run: Arc<Run>) {
        self.runs.insert(run_id.into(), run);
    }

    /// The plan now, if it was added.
    #[must_use]
    pub fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>> {
        self.plans.get(&plan_id.to_string())
    }

    /// The run now, if it was added.
    #[must_use]
    pub fn get_run(&self, run_id: &str) -> Option<Arc<Run>> {
        self.runs.get(&run_id.to_string())
    }

    /// The plan, waiting up to `max_wait` for it to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_plan(
        &self,
        plan_id: &str,
        max_wait: Duration,
    ) -> Result<Arc<dyn Plan>, WaitError> {
        self.plans.wait(&plan_id.to_string(), max_wait).await
    }

    /// The run, waiting up to `max_wait` for it to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_run(&self, run_id: &str, max_wait: Duration) -> Result<Arc<Run>, WaitError> {
        self.runs.wait(&run_id.to_string(), max_wait).await
    }

    /// Forgets a finished run.
    pub fn remove_run(&self, run_id: &str) -> Option<Arc<Run>> {
        self.runs.remove(&run_id.to_string())
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
