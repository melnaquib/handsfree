//! The middleware that sits in front of the tools of every driver. A request names its driver in
//! `run_cxt.driver_id`; before that driver's tool runs, the middleware reports progress, waits for
//! the driver's `step_turn` with the `run_cxt`, reports progress, replaces the args with what the
//! middleware's own `eval_overrides` returns (empty for now), and reports progress again. When the
//! tool has run, it tells the driver's `complete_step` what it returned. A request that names no known
//! driver is left alone.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use pmcp::server::tool_middleware::{ToolContext, ToolMiddleware};
use pmcp::RequestHandlerExtra;
use serde_json::Value;

use crate::StepError;

/// What the middleware waits for before a tool runs: the driver's [`crate::Driver::step_turn`].
pub type StepTurn = Arc<
    dyn Fn(Option<Value>) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync,
>;

/// What the middleware calls after a step's tool ran: the driver's [`crate::Driver::complete_step`],
/// with the call's `run_cxt` and the tool's result (its error as text).
pub type CompleteStepHook = Arc<dyn Fn(Option<Value>, Result<Value, String>) + Send + Sync>;

/// What the middleware calls to say where a request is: the driver's
/// [`crate::Driver::report_progress`].
pub type ReportProgress = Arc<dyn Fn(Option<i8>, Option<String>) + Send + Sync>;

/// What the middleware calls on one driver: its id and its hooks. Made by the driver, see
/// [`crate::Driver::coord_hooks`]; without `report_progress` nothing is reported.
pub struct DriverHooks {
    id: String,
    step_turn: StepTurn,
    report_progress: Option<ReportProgress>,
    complete_step: Option<CompleteStepHook>,
    tool_prefix: Option<String>,
}

impl std::fmt::Debug for DriverHooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DriverHooks")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl DriverHooks {
    /// The hooks of the driver with this id, which a request names in `run_cxt.driver_id`.
    pub fn new(id: impl Into<String>, step_turn: StepTurn) -> Self {
        Self {
            id: id.into(),
            step_turn,
            report_progress: None,
            complete_step: None,
            tool_prefix: None,
        }
    }

    /// The prefix of this driver's tool names (`a11y` for `a11y_click`): a tool named
    /// `<prefix>_...` is one of its step tools, which [`CoordMiddleware::reject_without_run_cxt`]
    /// refuses to call without a `run_cxt`.
    #[must_use]
    pub fn with_tool_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.tool_prefix = Some(prefix.into());
        self
    }

    fn owns_tool(&self, tool_name: &str) -> bool {
        self.tool_prefix
            .as_deref()
            .and_then(|p| tool_name.strip_prefix(p))
            .is_some_and(|rest| rest.starts_with('_'))
    }

    /// Sets what is told after the tool of a step ran.
    #[must_use]
    pub fn with_complete_step(mut self, complete_step: CompleteStepHook) -> Self {
        self.complete_step = Some(complete_step);
        self
    }

    /// Sets what is told where a request is.
    #[must_use]
    pub fn with_report_progress(mut self, report_progress: ReportProgress) -> Self {
        self.report_progress = Some(report_progress);
        self
    }

    fn progress(&self, msg: &str) {
        if let Some(report) = &self.report_progress {
            report(Some(0), Some(msg.to_string()));
        }
    }
}

/// One middleware for the whole server. A request that names a driver in `run_cxt.driver_id` runs
/// that driver's hooks; any other request (no `run_cxt`, no `driver_id`, a driver nobody
/// registered) goes through untouched.
#[derive(Debug, Default)]
pub struct CoordMiddleware {
    drivers: Vec<DriverHooks>,
    /// The `run_cxt` of the requests in flight, by request id: `on_response` does not get the
    /// args, so `on_request` leaves it here for it.
    in_flight: Mutex<HashMap<String, Value>>,
    /// Reject a call of a driver's step tool (see [`DriverHooks::with_tool_prefix`]) whose
    /// `run_cxt` is missing, null or empty. Off in `new`.
    reject_without_run_cxt: bool,
}

impl CoordMiddleware {
    pub fn new(drivers: Vec<DriverHooks>) -> Self {
        Self {
            drivers,
            in_flight: Mutex::default(),
            reject_without_run_cxt: false,
        }
    }

    /// Sets whether a step tool called without a `run_cxt` is rejected (the setting
    /// `run.reject_steps_without_run_cxt`).
    #[must_use]
    pub fn reject_without_run_cxt(mut self, reject: bool) -> Self {
        self.reject_without_run_cxt = reject;
        self
    }

    fn in_flight(&self) -> std::sync::MutexGuard<'_, HashMap<String, Value>> {
        self.in_flight
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn driver_of(&self, run_cxt: &Value) -> Option<&DriverHooks> {
        let id = run_cxt.get("driver_id").and_then(Value::as_str)?;
        self.drivers.iter().find(|d| d.id == id)
    }

    /// The args the tool will run with: the ones that came, with the `Expr`s of
    /// `run_cxt.args_overrides` evaluated and put in their place. Empty for now: the args go
    /// through as they are. It will call helper functions, and drivers' hooks to evaluate.
    #[allow(clippy::unused_async)]
    async fn eval_overrides(
        _driver: &DriverHooks,
        args: Value,
        _run_cxt: &Value,
    ) -> Result<Value, StepError> {
        Ok(args)
    }
}

#[async_trait]
impl ToolMiddleware for CoordMiddleware {
    /// For a request of a known driver: report progress, wait for `step_turn` with the `run_cxt`
    /// as the JSON it is, report progress, replace the args with what `eval_overrides` returns,
    /// report progress. `run_cxt` stays in the args. Nothing else about it is checked here: the
    /// tool's input struct has the field and deserializes it. If `eval_overrides` fails the call
    /// is rejected and the args are left as they came.
    async fn on_request(
        &self,
        tool_name: &str,
        args: &mut Value,
        _extra: &mut RequestHandlerExtra,
        context: &ToolContext,
    ) -> pmcp::Result<()> {
        tracing::info!(
            tool = tool_name,
            request = %context.request_id,
            run_cxt = %args.get("run_cxt").map(|v| v.to_string()).unwrap_or_default(),
            "tool call received"
        );
        let Some(run_cxt) = args
            .get("run_cxt")
            .filter(|v| !v.is_null() && v.as_object().is_none_or(|o| !o.is_empty()))
            .cloned()
        else {
            if self.reject_without_run_cxt && self.drivers.iter().any(|d| d.owns_tool(tool_name)) {
                return Err(pmcp::Error::validation(format!(
                    "`{tool_name}` was called without a `run_cxt`: this server runs steps only as part of a plan. Send `plan_and_run` and the call of every step together, each step call with its `run_cxt` (see the server instructions)."
                )));
            }
            return Ok(());
        };
        let Some(driver) = self.driver_of(&run_cxt) else {
            return Ok(());
        };
        self.in_flight()
            .insert(context.request_id.clone(), run_cxt.clone());
        driver.progress("step received");
        if let Err(reason) = (driver.step_turn)(Some(run_cxt.clone())).await {
            // The step will not run: the call is rejected with the reason, not left waiting.
            tracing::info!(tool = tool_name, request = %context.request_id, %reason, "step call rejected");
            self.in_flight().remove(&context.request_id);
            driver.progress(&format!("step rejected: {reason}"));
            return Err(pmcp::Error::validation(reason));
        }
        tracing::info!(tool = tool_name, request = %context.request_id, "step released");
        driver.progress("step turn");
        *args = Self::eval_overrides(driver, args.clone(), &run_cxt).await?;
        driver.progress("step ready");
        Ok(())
    }

    /// A request that failed (`on_request` of some middleware rejected it, or its tool errored):
    /// forgets what `on_request` noted of it, if `on_response` has not taken it already.
    async fn on_error(
        &self,
        _tool_name: &str,
        error: &pmcp::Error,
        context: &ToolContext,
    ) -> pmcp::Result<()> {
        tracing::info!(tool = _tool_name, request = %context.request_id, %error, "tool call failed");
        self.in_flight().remove(&context.request_id);
        Ok(())
    }

    /// For a request `on_request` noted: tells the driver the tool's result ([`DriverHooks`]'s
    /// `complete_step`; an error as its text). The result itself is left as it is.
    async fn on_response(
        &self,
        tool_name: &str,
        result: &mut pmcp::Result<Value>,
        context: &ToolContext,
    ) -> pmcp::Result<()> {
        tracing::info!(tool = tool_name, request = %context.request_id, ok = result.is_ok(), "tool call answered");
        let Some(run_cxt) = self.in_flight().remove(&context.request_id) else {
            return Ok(());
        };
        if let Some(hook) = self
            .driver_of(&run_cxt)
            .and_then(|d| d.complete_step.as_ref())
        {
            let told = match result {
                Ok(v) => Ok(v.clone()),
                Err(e) => Err(e.to_string()),
            };
            hook(Some(run_cxt), told);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "coord_middleware_tests.rs"]
mod tests;
