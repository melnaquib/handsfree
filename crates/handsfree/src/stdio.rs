//! MCP over stdio (FR-002). Standard output carries protocol bytes only.

use crate::config::RunConfig;
use crate::error::StartError;
use crate::http::build_server;

/// Serve a fresh server on standard input/output until stdin closes.
///
/// # Errors
/// [`StartError::Server`] when the server cannot be built or fails.
pub async fn start_mcp_stdio(cfg: &RunConfig) -> Result<(), StartError> {
    let server = build_server(cfg)?;
    server
        .run_stdio()
        .await
        .map_err(|e| StartError::Server(e.to_string()))
}
