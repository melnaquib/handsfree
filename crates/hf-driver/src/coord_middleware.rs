//! The middleware that sits in front of a driver's tools and may change the request params
//! before the tool runs.

use async_trait::async_trait;
use pmcp::server::tool_middleware::{ToolContext, ToolMiddleware};
use pmcp::RequestHandlerExtra;
use serde_json::Value;

/// Modifies the params of a tool request. It does nothing yet: what it changes is described later.
#[derive(Debug, Default, Clone, Copy)]
pub struct CoordMiddleware;

impl CoordMiddleware {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ToolMiddleware for CoordMiddleware {
    async fn on_request(
        &self,
        _tool_name: &str,
        _args: &mut Value,
        _extra: &mut RequestHandlerExtra,
        _context: &ToolContext,
    ) -> pmcp::Result<()> {
        Ok(())
    }
}
