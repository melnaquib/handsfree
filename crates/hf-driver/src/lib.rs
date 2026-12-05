//! Shared driver machinery. A driver is one per platform. It receives a plan as is and executes
//! it (a single step, a sequence, an FSM, a decision tree...); nothing here interprets plans.
//!
//! What this crate holds: steps as plain functions registered by name into a read map and an act
//! map ([`StepSet`]), the caps a driver reports ([`DriverCaps`]) and the
//! per-run context ([`DriverRunContext`]). Finding things (`list_windows`, `search`) is not a step:
//! it is discovery, a [`Driver`] method with a default that says "unsupported".

mod coord_middleware;
mod error;
mod registry;
mod sequence;
mod step_set;
pub mod utils;

use std::fmt::Display;
use std::future::Future;
use std::str::FromStr;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;

pub use coord_middleware::{CoordMiddleware, EvalOverrides, ReportProgress, StepTurn};
pub use error::{BuildError, StepError, StepResult};
pub use hf_driver_macros::{
    driver, step_act, step_act_input, step_act_output, step_read, step_read_input, step_read_output,
};
pub use linkme;
pub use registry::{drivers, DriverEntry, ErasedDriver, DRIVERS};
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

    /// The middleware that changes the params of this driver's tool requests, if one is set.
    fn coord_middleware(&self) -> Option<Arc<CoordMiddleware>> {
        None
    }

    /// Sets the middleware that changes the params of this driver's tool requests. A driver
    /// holds it as a member; the default drops it.
    fn set_coord_middleware(&self, _middleware: Arc<CoordMiddleware>) {}

    /// The driver's id, `"xa11y"` for the accessibility driver. Empty for now.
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

    /// Awaited by the [`CoordMiddleware`] after `step_turn`, with the call's args and its `run_cxt`
    /// as the JSON they came in. Returns the args the tool will run with: the default returns them
    /// as they are. A driver that evaluates `run_cxt.args_overrides` does it here.
    ///
    /// # Errors
    /// An error rejects the call before the step runs.
    fn eval_overrides(
        &self,
        args: serde_json::Value,
        run_cxt: Option<serde_json::Value>,
    ) -> impl Future<Output = Result<serde_json::Value, StepError>> + Send {
        let _ = run_cxt;
        async { Ok(args) }
    }

    /// Awaited by the [`CoordMiddleware`] before a step's tool runs, with the call's `run_cxt` as
    /// the JSON it came in (none if the call had none). Empty for now.
    fn step_turn(&self, run_cxt: Option<serde_json::Value>) -> impl Future<Output = ()> + Send {
        let _ = run_cxt;
        async {}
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
    /// sequence before any step runs.
    ///
    /// # Errors
    /// The plan was not approved.
    fn begin_plan(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _calls: &[Call],
        _mode: ApprovalMode,
    ) -> Result<(), StepError> {
        Ok(())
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
