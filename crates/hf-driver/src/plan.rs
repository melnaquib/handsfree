//! Plans and runs, as the driver's middleware sees them.
//!
//! A [`Plan`] is what a plan id names: it decides when a step may go ([`Plan::step_turn`]) and
//! evaluates the [`Expr`]s of a call ([`Plan::eval_expr`]). A [`Run`] is one execution of a plan:
//! it remembers which steps completed, when, and with what value. A driver hands them out by id,
//! see [`crate::Driver::get_plan`] and [`crate::Driver::get_run`].
//!
//! Compiles only for now: the questions marked OPEN are the owner's.

use std::collections::BTreeMap;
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

/// A plan, found by its id.
#[async_trait]
pub trait Plan: Send + Sync {
    /// The plan's id.
    fn id(&self) -> &str;

    /// Awaited before a step of this plan runs, with the call's `run_cxt` as the JSON it came in.
    /// Empty for now.
    async fn step_turn(&self, run_cxt: Option<Value>);

    /// Evaluates one `Expr` of this plan.
    ///
    /// # Errors
    /// `Unsupported` unless the plan evaluates that scheme.
    async fn eval_expr(&self, expr: &Expr) -> Result<EvalResult, StepError>;
}

/// A plan that runs its steps one after the other. Empty for now: it waits for nothing and
/// evaluates nothing.
#[derive(Debug, Clone)]
pub struct SequencePlan {
    id: String,
}

impl SequencePlan {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

#[async_trait]
impl Plan for SequencePlan {
    fn id(&self) -> &str {
        &self.id
    }

    async fn step_turn(&self, _run_cxt: Option<Value>) {}

    async fn eval_expr(&self, _expr: &Expr) -> Result<EvalResult, StepError> {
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

/// One execution of a plan, found by its id.
pub trait Run: Send + Sync {
    /// The id of the plan this is a run of.
    fn plan_id(&self) -> &str;

    /// Records that a step finished: when it started, when it ended and what it returned.
    /// Completing a step again replaces what was recorded.
    fn complete(&self, step_id: &str, start: SystemTime, end: SystemTime, value: Value);

    /// The steps completed so far, by step id.
    fn completed(&self) -> BTreeMap<String, Completed>;
}

/// A run that keeps what completed in memory.
#[derive(Debug)]
pub struct MemoryRun {
    plan_id: String,
    completed: Mutex<BTreeMap<String, Completed>>,
}

impl MemoryRun {
    pub fn new(plan_id: impl Into<String>) -> Self {
        Self {
            plan_id: plan_id.into(),
            completed: Mutex::default(),
        }
    }
}

impl Run for MemoryRun {
    fn plan_id(&self) -> &str {
        &self.plan_id
    }

    fn complete(&self, step_id: &str, start: SystemTime, end: SystemTime, value: Value) {
        let mut done = self
            .completed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        done.insert(step_id.to_string(), Completed { start, end, value });
    }

    fn completed(&self) -> BTreeMap<String, Completed> {
        self.completed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

/// The plans and the runs a driver knows, each in a [`WaitMap`] by id. A lookup may wait for the
/// plan or run to be added, for at most `max_wait` (the setting `run.plan_max_time_secs`).
#[derive(Debug)]
pub struct PlanRuns {
    plans: WaitMap<String, Arc<dyn Plan>>,
    runs: WaitMap<String, Arc<dyn Run>>,
    max_wait: Duration,
}

impl Default for PlanRuns {
    /// Waits as long as the default setting `run.plan_max_time_secs` says.
    fn default() -> Self {
        Self::new(hf_config::Run::default().plan_max_time())
    }
}

impl PlanRuns {
    #[must_use]
    pub fn new(max_wait: Duration) -> Self {
        Self {
            plans: WaitMap::new(),
            runs: WaitMap::new(),
            max_wait,
        }
    }

    /// The longest a `wait_*` call waits.
    #[must_use]
    pub fn max_wait(&self) -> Duration {
        self.max_wait
    }

    /// Adds a plan under its own id, replacing one with that id.
    pub fn add_plan(&self, plan: Arc<dyn Plan>) {
        self.plans.insert(plan.id().to_string(), plan);
    }

    /// Adds a run under `run_id`, replacing one with that id.
    pub fn add_run(&self, run_id: impl Into<String>, run: Arc<dyn Run>) {
        self.runs.insert(run_id.into(), run);
    }

    /// The plan now, if it was added.
    #[must_use]
    pub fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>> {
        self.plans.get(&plan_id.to_string())
    }

    /// The run now, if it was added.
    #[must_use]
    pub fn get_run(&self, run_id: &str) -> Option<Arc<dyn Run>> {
        self.runs.get(&run_id.to_string())
    }

    /// The plan, waiting up to `max_wait` for it to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_plan(&self, plan_id: &str) -> Result<Arc<dyn Plan>, WaitError> {
        self.plans.wait(&plan_id.to_string(), self.max_wait).await
    }

    /// The run, waiting up to `max_wait` for it to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_run(&self, run_id: &str) -> Result<Arc<dyn Run>, WaitError> {
        self.runs.wait(&run_id.to_string(), self.max_wait).await
    }

    /// Forgets a finished run.
    pub fn remove_run(&self, run_id: &str) -> Option<Arc<dyn Run>> {
        self.runs.remove(&run_id.to_string())
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
