//! The run configuration, built from [`Settings`].

use crate::error::StartError;
use crate::settings::Settings;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// What a run does. Fed only by [`Settings`] (and tests).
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
        Self::from_settings(&Settings::default())
    }
}

impl RunConfig {
    /// Build from settings. HTTP is always on the loopback interface: there
    /// is no bind-address setting (NFR-001).
    #[must_use]
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            http_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), settings.mcp.http.port),
            serve_stdio: settings.mcp.stdio,
            serve_http: settings.mcp.http.enabled,
            start_gui: settings.gui.enabled,
        }
    }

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
pub fn parse_args<I>(args: I) -> Result<(), StartError>
where
    I: IntoIterator<Item = String>,
{
    match args.into_iter().next() {
        Some(arg) => Err(StartError::UnknownArgument(arg)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_is_accepted() {
        assert!(parse_args(Vec::new()).is_ok());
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
    fn default_is_the_default_settings() {
        let cfg = RunConfig::default();
        assert_eq!(cfg.http_addr, SocketAddr::from(([127, 0, 0, 1], 54321)));
        assert!(cfg.serve_stdio && cfg.serve_http && cfg.start_gui);
    }

    #[test]
    fn settings_map_through_and_stay_loopback() {
        let mut s = Settings::default();
        s.mcp.http.port = 54400;
        s.mcp.http.enabled = false;
        s.mcp.stdio = false;
        s.gui.enabled = false;
        let cfg = RunConfig::from_settings(&s);
        assert_eq!(cfg.http_addr, SocketAddr::from(([127, 0, 0, 1], 54400)));
        assert!(!cfg.serve_http && !cfg.serve_stdio && !cfg.start_gui);
        assert!(cfg.http_addr.ip().is_loopback());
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
