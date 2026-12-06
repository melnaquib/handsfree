//! The middleware that sits in front of the tools of every driver. A request names its driver in
//! `run_cxt.driver_id`; before that driver's tool runs, the middleware reports progress, waits for
//! the driver's `step_turn` with the `run_cxt`, reports progress, replaces the args with what the
//! middleware's own `eval_overrides` returns (empty for now), and reports progress again. A
//! request that names no known driver is left alone.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use pmcp::server::tool_middleware::{ToolContext, ToolMiddleware};
use pmcp::RequestHandlerExtra;
use serde_json::Value;

use crate::StepError;

/// What the middleware waits for before a tool runs: the driver's [`crate::Driver::step_turn`].
pub type StepTurn =
    Arc<dyn Fn(Option<Value>) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// What the middleware calls to say where a request is: the driver's
/// [`crate::Driver::report_progress`].
pub type ReportProgress = Arc<dyn Fn(Option<i8>, Option<String>) + Send + Sync>;

/// What the middleware calls on one driver: its id and its hooks. Made by the driver, see
/// [`crate::Driver::coord_hooks`]; without `report_progress` nothing is reported.
pub struct DriverHooks {
    id: String,
    step_turn: StepTurn,
    report_progress: Option<ReportProgress>,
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
        }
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
}

impl CoordMiddleware {
    pub fn new(drivers: Vec<DriverHooks>) -> Self {
        Self { drivers }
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
        _tool_name: &str,
        args: &mut Value,
        _extra: &mut RequestHandlerExtra,
        _context: &ToolContext,
    ) -> pmcp::Result<()> {
        let Some(run_cxt) = args.get("run_cxt").filter(|v| !v.is_null()).cloned() else {
            return Ok(());
        };
        let Some(driver) = run_cxt
            .get("driver_id")
            .and_then(Value::as_str)
            .and_then(|id| self.drivers.iter().find(|d| d.id == id))
        else {
            return Ok(());
        };
        driver.progress("step received");
        (driver.step_turn)(Some(run_cxt.clone())).await;
        driver.progress("step turn");
        *args = Self::eval_overrides(driver, args.clone(), &run_cxt).await?;
        driver.progress("step ready");
        Ok(())
    }
}

#[cfg(test)]
#[path = "coord_middleware_tests.rs"]
mod tests;
