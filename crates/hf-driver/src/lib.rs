//! Shared driver machinery. A driver is one per platform. It receives a plan as is and executes
//! it (a single step, a sequence, an FSM, a decision tree...); nothing here interprets plans.
//!
//! What this crate holds: steps as plain functions registered by name into a read map and an act
//! map ([`StepSet`]), the caps a driver reports ([`DriverCaps`]) and the
//! per-run context ([`DriverRunContext`]). Finding things (`list_windows`, `search`) is not a step:
//! it is discovery, a [`Driver`] method with a default that says "unsupported".

mod cel_seq_engine;
mod coord_middleware;
mod error;
pub mod human;
mod plan;
mod plan_tree;
mod registry;
mod run_steps;
mod sequence;
mod step_set;
pub mod utils;

use std::fmt::Display;
use std::future::Future;
use std::str::FromStr;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;

pub use cel_seq_engine::{CelSeqEngine, VarMap};
pub use coord_middleware::{
    CompleteStepHook, CoordMiddleware, DriverHooks, ReportProgress, StepTurn,
};
pub use error::{BuildError, StepError, StepResult};
pub use hf_driver_macros::{
    driver, step_act, step_act_input, step_act_output, step_read, step_read_input, step_read_output,
};
pub use linkme;
pub use plan::{
    Completed, DriverPlanError, DuplicateRev, Plan, PlanRuns, Run, RunEnd, SequencePlan,
    StepFailure, ToolResult, DEFAULT_STEP_DELAY_MS,
};
pub use plan_tree::{
    assign_ids, fill_ids, Approval, Danger, Segment, StepId, StepIdError, StepSpec, STEP_ID_PATTERN,
};
pub use registry::{drivers, DriverEntry, ErasedDriver, DRIVERS};
pub use run_steps::{run_steps, step_turns};
pub use sequence::{run_sequence, ApprovalMode, Call, SequenceError};
pub use step_set::{
    Discovery, DriverCaps, IntoStep, StepFn, StepKind, StepSet, WithCtx, WithoutCtx,
};

/// Per-session state shared by the runs of a session. Empty for now.
#[derive(Debug, Default, Clone)]
pub struct ToolSession {}

/// What a step gets: the session and the driver's own per-run state `R`.
#[derive(Debug, Clone, Default)]
pub struct DriverRunContext<R = ()> {
    pub session: ToolSession,
    pub state: R,
}

impl<R> DriverRunContext<R> {
    pub fn new(state: R) -> Self {
        Self {
            session: ToolSession::default(),
            state,
        }
    }
}

impl<R: Default> DriverRunContext<R> {
    /// An empty session and a default `Run`: what a driver without run state starts.
    pub fn empty() -> Self {
        Self::new(R::default())
    }
}

/// A driver: its steps, how a run starts, and the discovery calls it may support.
pub trait Driver {
    /// What a run of this driver needs (a provider handle, an id table...).
    type Run;

    /// Called once when the driver is set up. A driver that needs set-up (installing its
    /// middleware, say) does it here; the default does nothing.
    fn init(&self) {}

    /// What the server's [`CoordMiddleware`] calls on this driver: its [`Driver::id`] and its
    /// `step_turn` and `report_progress`. The hooks hold the driver's state
    /// weakly. The default is none: the driver is not coordinated.
    fn coord_hooks(&self) -> Option<DriverHooks> {
        None
    }

    /// The latest revision of the plan with this id, if this driver has it. The default has none.
    fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>> {
        let _ = plan_id;
        None
    }

    /// The exact revision of the plan, if this driver has it. The default has none.
    fn get_plan_rev(&self, plan_id: &str, rev: u64) -> Option<Arc<dyn Plan>> {
        let _ = (plan_id, rev);
        None
    }

    /// The revisions this driver has of the plan, sorted. The default has none.
    fn plan_revs(&self, plan_id: &str) -> Vec<u64> {
        let _ = plan_id;
        Vec::new()
    }

    /// Adds a plan to this driver, next to the other revisions of its id. The default has no
    /// store and says so.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it; the same id and rev twice is an error.
    fn add_plan(&self, plan: Arc<dyn Plan>) -> Result<(), DriverPlanError> {
        let _ = plan;
        Err(DriverPlanError::Unsupported("plans"))
    }

    /// Adds a run of a plan this driver has; assigns its id if the run has none and answers it. A
    /// `prerun` must name a run the driver has. The default has no store and says so.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it; the plan or the prerun is unknown.
    fn add_run(&self, run: Run) -> Result<String, DriverPlanError> {
        let _ = run;
        Err(DriverPlanError::Unsupported("runs"))
    }

    /// Sets up what a run needs before it goes (its engine, say). Called first by
    /// [`Driver::do_run`]. Does nothing by default.
    fn init_run(&self, run_id: &str) {
        let _ = run_id;
    }

    /// Undoes [`Driver::init_run`] when the run is over: drops what the run needed (its engine,
    /// say). Called last by [`Driver::do_run`]. Does nothing by default.
    fn deinit_run(&self, run_id: &str) {
        let _ = run_id;
    }

    /// Does the run `run_id` names: [`Driver::init_run`], then for each turn of its steps
    /// ([`step_turns`]) [`Driver::do_run_step`] for each step and [`Driver::report_progress`]. Loops
    /// and branches come later.
    ///
    /// # Errors
    /// `UnknownRun` if the driver has no such run; `UnknownPlan` if it lacks the run's plan.
    fn do_run(&self, run_id: &str) -> impl Future<Output = Result<(), DriverPlanError>> + Send
    where
        Self: Sync,
    {
        async move {
            let run = self
                .get_run(run_id)
                .ok_or_else(|| DriverPlanError::UnknownRun(run_id.to_string()))?;
            let plan = self
                .get_plan_rev(run.plan_id(), run.plan_rev())
                .ok_or_else(|| DriverPlanError::UnknownPlan {
                    plan_id: run.plan_id().to_string(),
                    rev: run.plan_rev(),
                })?;
            tracing::info!(run_id, plan_id = run.plan_id(), "run started");
            self.init_run(run_id);
            let mut turns = std::pin::pin!(step_turns(Arc::clone(&run), Arc::clone(&plan)));
            while let Some(ids) =
                std::future::poll_fn(|cx| futures_core::Stream::poll_next(turns.as_mut(), cx)).await
            {
                for id in ids {
                    tracing::info!(run_id, step_id = %id, "step starts");
                    self.do_run_step(&run, plan.as_ref(), &id).await;
                    tracing::info!(run_id, step_id = %id, "step is done");
                    self.report_progress(None, Some(format!("step {id}")));
                }
            }
            tracing::info!(run_id, "no step is left; run finishes");
            run.finish();
            self.deinit_run(run_id);
            tracing::info!(run_id, "run ended");
            Ok(())
        }
    }

    /// Does one step of a run:
    /// 1. starts the pre-delay and evaluates the pre-conditions ([`Driver::eval_expr`], after
    ///    [`Driver::set_vars`]) while it runs; the values go to [`Run::set_pre_conds`]. If one is false the step is skipped
    ///    ([`Run::skip`]) without any wait. Else it waits for the pre-delay to end;
    /// 2. [`Driver::run_step`] releases the step and waits for its tool's result (which
    ///    [`Driver::complete_step`] reports and records on the run). A step that fails fails the
    ///    run ([`Run::fail`]);
    /// 3. starts the post-delay and evaluates the post-conditions while it runs; the values go to
    ///    [`Driver::set_post_conds`]. A false one fails the run, or only warns ([`Run::warn`]) if
    ///    the step is `warn_on_fail`;
    /// 4. if the step has branches, its result picks one ([`branch_number`] of the result, or of
    ///    its `value` member): [`Run::choose`]. A number with no such branch warns and no branch
    ///    goes; a result that is not a whole number from 1 fails the run. Then it waits for
    ///    the post-delay to end.
    ///
    /// The step's settings come from [`Plan::step_spec`], and this merges them: a wait in
    /// milliseconds is the driver's setting ([`Driver::pre_delay_setting`]), else the plan's ([`Plan::pre_delay_ms`]), else none; a step warns on failure if it says so or the
    /// plan does ([`Plan::warn_on_fail`]). The conditions read the results of the steps done so far.
    fn do_run_step(
        &self,
        run: &Run,
        plan: &dyn Plan,
        step_id: &str,
    ) -> impl Future<Output = ()> + Send
    where
        Self: Sync,
    {
        async move {
            let Some(run_id) = run.id() else {
                return run.fail(step_id, "the run has no id");
            };
            let spec = plan.step_spec(step_id).unwrap_or_default();
            let wait = |ms: Option<u64>| {
                tokio::time::sleep(std::time::Duration::from_millis(ms.unwrap_or(0)))
            };
            let cond = |expr: &hf_core::Expr| -> Result<bool, StepError> {
                let value = self.eval_expr(run_id, expr)?;
                value.as_bool().ok_or_else(|| {
                    StepError::BadArgs(format!("condition gave {value}, not a bool"))
                })
            };
            // A sleep's deadline is set when it is made, so it runs while the conditions do.
            let pre_wait = wait(
                self.pre_delay_setting()
                    // .or(spec.pre_delay_ms)   // per-step delays are commented out
                    .or_else(|| plan.pre_delay_ms()),
            );
            let mut pre = Vec::new();
            self.set_vars(run_id, run.results());
            for expr in &spec.pre_conds {
                match cond(expr) {
                    Ok(ok) => pre.push(ok),
                    Err(e) => return run.fail(step_id, e.to_string()),
                }
            }
            run.set_pre_conds(step_id, pre.clone());
            if let Some(i) = pre.iter().position(|ok| !ok) {
                return run.skip(step_id, format!("pre-condition {} is false", i + 1));
            }
            pre_wait.await;
            if let Err(e) = self.run_step(run, step_id).await {
                return run.fail(step_id, e.to_string());
            }
            let post_wait = wait(
                self.post_delay_setting()
                    // .or(spec.post_delay_ms)
                    .or_else(|| plan.post_delay_ms()),
            );
            let mut post = Vec::new();
            self.set_vars(run_id, run.results());
            for expr in &spec.post_conds {
                match cond(expr) {
                    Ok(ok) => post.push(ok),
                    Err(e) => return run.fail(step_id, e.to_string()),
                }
            }
            run.set_post_conds(step_id, post.clone());
            if let Some(i) = post.iter().position(|ok| !ok) {
                let message = format!("post-condition {} is false", i + 1);
                if spec.warn_on_fail || plan.warn_on_fail(step_id) {
                    run.warn(step_id, message);
                } else {
                    return run.fail(step_id, message);
                }
            }
            if spec.is_branch() {
                let result = run.results().get(step_id).cloned().unwrap_or_default();
                let value = match result.get("value") {
                    Some(v) => v.clone(),
                    None => result,
                };
                let count = u32::try_from(spec.branches.len()).unwrap_or(u32::MAX);
                match branch_number(&value) {
                    Ok(n) => {
                        if !(1..=count).contains(&n) {
                            run.warn(
                                step_id,
                                format!("branch {n} does not exist (branches are 1 to {count})"),
                            );
                        }
                        run.choose(step_id, n);
                    }
                    Err(message) => return run.fail(step_id, message),
                }
            }
            post_wait.await;
        }
    }

    /// The wait before a step, in milliseconds, that the driver's settings give; it beats the
    /// step's and the plan's. None by default.
    fn pre_delay_setting(&self) -> Option<u64> {
        None
    }

    /// The wait after a step's result, in milliseconds, that the driver's settings give; it beats
    /// the step's and the plan's. None by default.
    fn post_delay_setting(&self) -> Option<u64> {
        None
    }

    /// Gives the engine of the run `run_id` the results to read, normally [`Run::results`]: one
    /// shared map, not a copy. Called by [`Driver::do_run_step`] before the conditions of a stage
    /// are evaluated. Does nothing by default.
    fn set_vars(&self, run_id: &str, results: Arc<VarMap>) {
        let _ = (run_id, results);
    }

    /// Evaluates `expr` with the run `run_id`'s engine ([`CelSeqEngine::eval`]), over the variables
    /// [`Driver::set_vars`] gave it, and gives its value as JSON.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it; the engine's error.
    fn eval_expr(
        &self,
        run_id: &str,
        expr: &hf_core::Expr,
    ) -> Result<serde_json::Value, StepError> {
        let _ = (run_id, expr);
        Err(StepError::Unsupported("eval_expr"))
    }

    /// Releases one step of a run and waits for its tool's result. The step's tool is called from
    /// outside, by the client; this lets its call through. The result comes from
    /// [`Driver::complete_step`]. Empty for now: it answers `Unsupported`, so
    /// [`Driver::do_run_step`] fails the run.
    ///
    /// # Errors
    /// `Unsupported` until a driver builds it; the tool's error.
    fn run_step(
        &self,
        run: &Run,
        step_id: &str,
    ) -> impl Future<Output = Result<ToolResult, StepError>> + Send {
        let _ = (run, step_id);
        async { Err(StepError::Unsupported("run_step")) }
    }

    /// Told by the [`CoordMiddleware`] after a step's tool ran: the call's `run_cxt` as the JSON
    /// it came in, and the tool's result (its error as text). A driver records the result on the
    /// run ([`Run::complete`]) and unlocks [`Driver::run_step`]. Empty for now.
    fn complete_step(
        &self,
        run_cxt: Option<serde_json::Value>,
        result: Result<serde_json::Value, String>,
    ) {
        let _ = (run_cxt, result);
    }

    /// The plan a run follows: the exact id and rev the run names, not the latest.
    fn run_plan(&self, run_id: &str) -> Option<Arc<dyn Plan>> {
        let run = self.get_run(run_id)?;
        self.get_plan_rev(run.plan_id(), run.plan_rev())
    }

    /// The run with this id, if this driver has it. The default has none.
    fn get_run(&self, run_id: &str) -> Option<Arc<Run>> {
        let _ = run_id;
        None
    }

    /// Ends the run `run_cxt` names, with `end_step_id` the call's step (the logic of the common
    /// step `run_end`). True if this call ended it, false if it was already over. The driver is for
    /// all plans, so this is here and a driver's `run_end` step only calls it.
    ///
    /// # Errors
    /// `NoContext` without a run context, `BadArgs` if the driver has no such run.
    fn end_run(
        &self,
        run_cxt: Option<hf_core::RunContext>,
        success: Option<bool>,
    ) -> Result<bool, StepError> {
        let cxt = run_cxt.ok_or(StepError::NoContext)?;
        let run = self
            .get_run(&cxt.run_id)
            .ok_or_else(|| StepError::BadArgs(format!("unknown run: {}", cxt.run_id)))?;
        Ok(run.end(&cxt.step_id, success))
    }

    /// The driver's id, `"xa11y"` for the accessibility driver. A request names it in
    /// `run_cxt.driver_id`. Empty for now.
    fn id(&self) -> &str {
        ""
    }

    /// A description of the driver. Empty for now.
    fn descr(&self) -> &str {
        ""
    }

    /// Told by the [`CoordMiddleware`] where a request is: `progress` (none if unknown) and a
    /// message. Empty for now.
    fn report_progress(&self, progress: Option<i8>, msg: Option<String>) {
        let _ = (progress, msg);
    }

    /// Awaited by the [`CoordMiddleware`] before a step's tool runs, with the call's `run_cxt` as
    /// the JSON it came in (none if the call had none). `Ok` lets the tool run; `Err` with a reason
    /// rejects the call (the step will not run: its branch was not taken, it was skipped, the run is
    /// over). Lets everything through by default.
    ///
    /// # Errors
    /// The reason the step's tool must not run.
    fn step_turn(
        &self,
        run_cxt: Option<serde_json::Value>,
    ) -> impl Future<Output = Result<(), String>> + Send {
        let _ = run_cxt;
        async { Ok(()) }
    }

    /// The registered steps and the description.
    fn steps(&self) -> &StepSet<Self::Run>;

    /// Starts a run and provides its context. A driver without run state returns
    /// [`DriverRunContext::empty`]; one that carries state (a provider handle, an id table) puts
    /// it in the context here.
    ///
    /// Rust cannot give this a default body: a default would have to build a `Run` out of
    /// nothing, which only works when `Run: Default`, and a bound on the method would then bind
    /// every caller.
    fn start_run(&self) -> DriverRunContext<Self::Run>;

    /// Lists the top-level windows. A discovery call, not a step.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it.
    fn list_windows(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _args: serde_json::Value,
    ) -> StepResult {
        Err(StepError::Unsupported("list_windows"))
    }

    /// Finds nodes with a selector string. A discovery call, not a step.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it.
    fn search(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _selector: &str,
        _args: serde_json::Value,
    ) -> StepResult {
        Err(StepError::Unsupported("search"))
    }

    /// How [`run_sequence`] is approved unless the caller asks for stricter. A driver that has no
    /// approvals of its own leaves this at the default.
    fn sequence_approval(&self) -> ApprovalMode {
        ApprovalMode::default()
    }

    /// Called once before a sequence runs, after its steps were checked. A driver that asks the
    /// human, or loosens its per-step asking for the plan, does it here; an error stops the
    /// sequence before any step runs. Async because asking the human waits.
    ///
    /// # Errors
    /// The plan was not approved.
    fn begin_plan(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _calls: &[Call],
        _mode: ApprovalMode,
    ) -> impl Future<Output = Result<(), StepError>> + Send {
        async { Ok(()) }
    }

    /// Called before each step of a sequence. `takes_refs` is true when the step takes values from
    /// earlier results (`$call[N]`): what the human approved for it was only a placeholder, so a
    /// driver may decide that the plan approval does not stand in for the step's own approval.
    fn before_call(&self, _ctx: &DriverRunContext<Self::Run>, _call: &Call, _takes_refs: bool) {}

    /// Called after the sequence ended, however it ended, also when a step panics. Undoes what
    /// [`Driver::begin_plan`] set.
    fn end_plan(&self, _ctx: &DriverRunContext<Self::Run>) {}

    /// What this driver supports: the registered step names and the declared discovery calls.
    fn driver_caps(&self) -> DriverCaps {
        self.steps().caps()
    }
}

/// The branch number a value means: a whole number from 1 and nothing else (a bool, a string, a
/// fraction, 0 or a negative number is an error). A number past `u32` is given as `u32::MAX`, which
/// no branch has.
fn branch_number(value: &serde_json::Value) -> Result<u32, String> {
    match value {
        serde_json::Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) if i >= 1 => Ok(u32::try_from(i).unwrap_or(u32::MAX)),
            (Some(_), _) => Err(format!(
                "branch value {value} is below 1 (branches count from 1)"
            )),
            (None, Some(_)) => Ok(u32::MAX),
            _ => Err(format!("branch value {value} is not a whole number")),
        },
        other => Err(format!(
            "branch value {other} is not a whole number (the branch number, from 1)"
        )),
    }
}

/// The target as a typed id, or `MissingTarget` / `BadTarget`.
///
/// # Errors
/// No target was given, or it does not parse as `T`.
pub fn require_target<T>(target: Option<&str>) -> Result<T, StepError>
where
    T: FromStr,
    T::Err: Display,
{
    let text = target.ok_or(StepError::MissingTarget)?;
    text.parse()
        .map_err(|e: T::Err| StepError::BadTarget(e.to_string()))
}

/// The arguments as `A`; `null` counts as an empty object, so a step whose fields are all optional
/// can be called without arguments.
///
/// # Errors
/// `BadArgs` with the parser's message.
pub fn parse_args<A: DeserializeOwned>(args: serde_json::Value) -> Result<A, StepError> {
    let args = if args.is_null() {
        serde_json::json!({})
    } else {
        args
    };
    serde_json::from_value(args).map_err(|e| StepError::BadArgs(e.to_string()))
}

/// A step's output as JSON.
///
/// # Errors
/// The value cannot be serialized.
pub fn reply<T: Serialize>(value: &T) -> StepResult {
    serde_json::to_value(value).map_err(StepError::failed)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
