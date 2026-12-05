//! The middleware that sits in front of a driver's tools. On every request, before the tool runs:
//! it reports progress, takes the optional `run_cxt` argument as the JSON it is and waits for the
//! driver's `step_turn` with it, reports progress, replaces the args with what the driver's
//! `eval_overrides` returns, and reports progress again.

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

/// What the middleware calls after `step_turn`: the driver's [`crate::Driver::eval_overrides`]. It
/// gets the call's args and its `run_cxt` and returns the args the tool will run with.
pub type EvalOverrides = Arc<
    dyn Fn(Value, Option<Value>) -> Pin<Box<dyn Future<Output = Result<Value, StepError>> + Send>>
        + Send
        + Sync,
>;

/// What the middleware calls to say where a request is: the driver's
/// [`crate::Driver::report_progress`].
pub type ReportProgress = Arc<dyn Fn(Option<i8>, Option<String>) + Send + Sync>;

/// Runs, for every request of a driver's tools, the driver's `report_progress`, `step_turn` and
/// `eval_overrides`. Without `eval_overrides` the args go through as they are; without
/// `report_progress` nothing is reported.
pub struct CoordMiddleware {
    step_turn: StepTurn,
    eval_overrides: Option<EvalOverrides>,
    report_progress: Option<ReportProgress>,
}

impl std::fmt::Debug for CoordMiddleware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CoordMiddleware").finish_non_exhaustive()
    }
}

impl CoordMiddleware {
    pub fn new(step_turn: StepTurn) -> Self {
        Self {
            step_turn,
            eval_overrides: None,
            report_progress: None,
        }
    }

    /// Sets what replaces the args after `step_turn`.
    #[must_use]
    pub fn with_eval_overrides(mut self, eval_overrides: EvalOverrides) -> Self {
        self.eval_overrides = Some(eval_overrides);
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

#[async_trait]
impl ToolMiddleware for CoordMiddleware {
    /// `run_cxt` stays in the args. A null or missing one is none. Nothing about it is checked
    /// here: the tool's input struct has the field and deserializes it. If `eval_overrides` fails
    /// the call is rejected and the args are left as they came.
    async fn on_request(
        &self,
        _tool_name: &str,
        args: &mut Value,
        _extra: &mut RequestHandlerExtra,
        _context: &ToolContext,
    ) -> pmcp::Result<()> {
        self.progress("step received");
        let run_cxt = args.get("run_cxt").filter(|v| !v.is_null()).cloned();
        (self.step_turn)(run_cxt.clone()).await;
        self.progress("step turn");
        if let Some(eval) = &self.eval_overrides {
            *args = eval(args.clone(), run_cxt).await?;
        }
        self.progress("step ready");
        Ok(())
    }
}

#[cfg(test)]
#[path = "coord_middleware_tests.rs"]
mod tests;
