//! The run configuration. Built from [`crate::defaults`] only (C-005).

use crate::defaults;
use crate::error::StartError;
use std::net::SocketAddr;

/// What a run does. No file, option or environment variable feeds it yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunConfig {
    /// Where the HTTP transport binds.
    pub http_addr: SocketAddr,
    /// Serve MCP over stdio.
    pub serve_stdio: bool,
    /// Serve MCP over HTTP.
    pub serve_http: bool,
    /// Call the GUI start hook.
    pub start_gui: bool,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            http_addr: defaults::http_addr(),
            serve_stdio: defaults::SERVE_STDIO,
            serve_http: defaults::SERVE_HTTP,
            start_gui: defaults::START_GUI,
        }
    }
}

impl RunConfig {
    /// Use another HTTP address (tests use port 0). The loopback rule is
    /// enforced where the address is bound, not here.
    #[must_use]
    pub fn with_http_addr(mut self, addr: SocketAddr) -> Self {
        self.http_addr = addr;
        self
    }

    /// Do not serve stdio (tests that must keep stdin free).
    #[must_use]
    pub fn without_stdio(mut self) -> Self {
        self.serve_stdio = false;
        self
    }
}

/// Parse the command line (without the program name). No options exist yet:
/// any argument is refused.
///
/// # Errors
/// [`StartError::UnknownArgument`] naming the first argument.
pub fn parse_args<I>(args: I) -> Result<RunConfig, StartError>
where
    I: IntoIterator<Item = String>,
{
    match args.into_iter().next() {
        Some(arg) => Err(StartError::UnknownArgument(arg)),
        None => Ok(RunConfig::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_gives_defaults() {
        assert_eq!(parse_args(Vec::new()).unwrap(), RunConfig::default());
    }

    #[test]
    fn any_argument_is_refused_by_name() {
        for arg in ["--help", "foo", "-x"] {
            let err = parse_args(vec![arg.to_string()]).unwrap_err();
            assert!(matches!(&err, StartError::UnknownArgument(a) if a == arg));
            assert!(err.to_string().contains(arg));
        }
    }

    #[test]
    fn default_equals_defaults() {
        let cfg = RunConfig::default();
        assert_eq!(cfg.http_addr, defaults::http_addr());
        assert_eq!(cfg.serve_stdio, defaults::SERVE_STDIO);
        assert_eq!(cfg.serve_http, defaults::SERVE_HTTP);
        assert_eq!(cfg.start_gui, defaults::START_GUI);
    }

    #[test]
    fn helpers_override_only_their_field() {
        let addr = SocketAddr::from(([127, 0, 0, 1], 0));
        let cfg = RunConfig::default().with_http_addr(addr).without_stdio();
        assert_eq!(cfg.http_addr, addr);
        assert!(!cfg.serve_stdio);
        assert!(cfg.serve_http && cfg.start_gui);
    }
}
