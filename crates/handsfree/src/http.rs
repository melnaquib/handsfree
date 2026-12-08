//! MCP over HTTP, loopback only (FR-003, NFR-002).
//!
//! The template's `hf_server_common::run_http` is not reused: it binds
//! `0.0.0.0` with any origin and logs to standard output.

use crate::config::RunConfig;
use crate::error::StartError;
use pmcp::server::streamable_http_server::{StreamableHttpServer, StreamableHttpServerConfig};
use pmcp::Server;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::task::JoinHandle;

/// Build the MCP server both transports serve. One builder, so both expose
/// the same tools (FR-004).
pub(crate) fn build_server(cfg: &RunConfig) -> Result<Server, StartError> {
    hf_handeye_core::build_handeye_server_with(&cfg.settings)
        .map_err(|e| StartError::Server(e.to_string()))
}

/// A running HTTP transport.
#[derive(Debug)]
pub struct HttpHandle {
    addr: SocketAddr,
    task: JoinHandle<()>,
}

impl HttpHandle {
    /// The address actually bound (useful with port 0).
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Stop serving and wait until the listener is closed.
    pub async fn stop(self) {
        self.task.abort();
        // The task ends with a cancellation error; that is the expected result.
        let _ = self.task.await;
    }
}

/// Bind the HTTP transport on `cfg.http_addr` and serve a fresh server.
///
/// # Errors
/// [`StartError::NotLoopback`] for a non-loopback address (checked here, so no
/// caller can weaken it), [`StartError::HttpBind`] when binding fails.
pub async fn start_mcp_http(cfg: &RunConfig) -> Result<HttpHandle, StartError> {
    let addr = cfg.http_addr;
    if !addr.ip().is_loopback() {
        return Err(StartError::NotLoopback(addr));
    }
    let server = Arc::new(build_server(cfg)?);
    let config = StreamableHttpServerConfig {
        session_id_generator: None, // stateless: tools hold no per-client state
        enable_json_response: true,
        allowed_origins: None, // None means localhost origins only
        // The instructions go out in the reply to `initialize` (pmcp cannot set them itself).
        http_middleware: Some(hf_handeye_core::http_middleware(
            cfg.settings.mcp.force_read_only_hints,
        )),
        ..Default::default()
    };
    let http = StreamableHttpServer::with_config_concurrent(addr, server, config);
    let (bound, task) = http.start().await.map_err(|e| StartError::HttpBind {
        addr,
        reason: e.to_string(),
    })?;
    tracing::info!(%bound, "MCP over HTTP listening");
    Ok(HttpHandle { addr: bound, task })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both transports call `build_server`, so this is the tool surface of
    /// each. pmcp has no public tool-list accessor; the stdio and HTTP lists
    /// are compared end to end by the process test.
    #[test]
    fn builder_registers_the_template_tool() {
        let cfg = RunConfig::default();
        let a = build_server(&cfg).unwrap();
        let b = build_server(&cfg).unwrap();
        assert!(a.has_tool("add") && b.has_tool("add"));
    }
}
