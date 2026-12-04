//! The middleware that sits in front of a driver's tools. Before the tool runs it takes the
//! optional `run_cxt` argument as the JSON it is and waits for the driver's `step_turn` with it.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use pmcp::server::tool_middleware::{ToolContext, ToolMiddleware};
use pmcp::RequestHandlerExtra;
use serde_json::Value;

/// What the middleware waits for before a tool runs: the driver's [`crate::Driver::step_turn`].
pub type StepTurn =
    Arc<dyn Fn(Option<Value>) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// Gives the `run_cxt` of the args, as it is, to `step_turn` and waits for it.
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
    /// `run_cxt` stays in the args. A null or missing one is none. Nothing is checked here: the
    /// tool's input struct has the field and deserializes it.
    async fn on_request(
        &self,
        _tool_name: &str,
        args: &mut Value,
        _extra: &mut RequestHandlerExtra,
        _context: &ToolContext,
    ) -> pmcp::Result<()> {
        let run_cxt = args.get("run_cxt").filter(|v| !v.is_null()).cloned();
        (self.step_turn)(run_cxt).await;
        Ok(())
    }
}

#[cfg(test)]
#[path = "coord_middleware_tests.rs"]
mod tests;
