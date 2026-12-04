//! The middleware that sits in front of a driver's tools. Before the tool runs it takes the
//! optional `run_cxt` argument, copies it into the call's metadata and waits for the driver's
//! `step_turn`.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use hf_core::RunContext;
use pmcp::server::tool_middleware::{ToolContext, ToolMiddleware};
use pmcp::RequestHandlerExtra;
use serde_json::Value;

/// The key of the copied `run_cxt` in the call's metadata, as the JSON text it came in.
pub const RUN_CXT_KEY: &str = "run_cxt";

/// What the middleware waits for before a tool runs: the driver's [`crate::Driver::step_turn`].
pub type StepTurn =
    Arc<dyn Fn(Option<RunContext>) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// Copies `run_cxt` from the args into the call's metadata, then waits for `step_turn`.
pub struct CoordMiddleware {
    step_turn: StepTurn,
}

impl std::fmt::Debug for CoordMiddleware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CoordMiddleware").finish_non_exhaustive()
    }
}

impl CoordMiddleware {
    pub fn new(step_turn: StepTurn) -> Self {
        Self { step_turn }
    }
}

#[async_trait]
impl ToolMiddleware for CoordMiddleware {
    /// `run_cxt` stays in the args: it is only copied.
    ///
    /// # Errors
    /// `run_cxt` is there and is not a [`RunContext`].
    async fn on_request(
        &self,
        _tool_name: &str,
        args: &mut Value,
        extra: &mut RequestHandlerExtra,
        _context: &ToolContext,
    ) -> pmcp::Result<()> {
        let mut run_cxt = None;
        if let Some(value) = args.get("run_cxt").filter(|v| !v.is_null()) {
            run_cxt = Some(
                serde_json::from_value::<RunContext>(value.clone())
                    .map_err(|e| pmcp::Error::invalid_params(format!("bad run_cxt: {e}")))?,
            );
            extra.set_metadata(RUN_CXT_KEY.to_string(), value.to_string());
        }
        (self.step_turn)(run_cxt).await;
        Ok(())
    }
}

#[cfg(test)]
#[path = "coord_middleware_tests.rs"]
mod tests;
