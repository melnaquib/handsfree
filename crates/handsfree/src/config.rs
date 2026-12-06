//! The run configuration, built from [`Settings`].

use crate::error::StartError;
use hf_config::{SequenceApproval, Settings};
use hf_driver_a11y::A11yDriver;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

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
    /// How a sequence of steps is approved (`run.sequence_approval`).
    pub sequence_approval: SequenceApproval,
    /// How long to wait for the human to answer an approval request (`run.approval_timeout_secs`).
    pub approval_timeout: Duration,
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
            sequence_approval: settings.run.sequence_approval,
            approval_timeout: settings.run.approval_timeout(),
        }
    }

    /// The accessibility driver with this run's approval settings.
    #[must_use]
    pub fn a11y_driver(&self) -> A11yDriver {
        A11yDriver::with_approval(self.sequence_approval, self.approval_timeout)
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

/// What the command line asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Run handsfree (no argument).
    Serve,
    /// Show the Settings window and exit (`handsfree settings`; the tray starts it). `minimized`
    /// (`handsfree settings minimized`) starts it minimized.
    Settings {
        /// Start minimized.
        minimized: bool,
    },
    /// Show the About window and exit (`handsfree about`; the tray starts it). `minimized`
    /// (`handsfree about minimized`) starts it minimized.
    About {
        /// Start minimized.
        minimized: bool,
    },
}

/// Parse the command line (without the program name). There are no options; the only arguments
/// are the window names `settings` and `about`.
///
/// # Errors
/// [`StartError::UnknownArgument`] naming the first argument.
pub fn parse_args<I>(args: I) -> Result<Command, StartError>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    match args.next().as_deref() {
        None => Ok(Command::Serve),
        Some("settings") => Ok(Command::Settings {
            minimized: args.next().as_deref() == Some("minimized"),
        }),
        Some("about") => Ok(Command::About {
            minimized: args.next().as_deref() == Some("minimized"),
        }),
        Some(arg) => Err(StartError::UnknownArgument(arg.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_serves_and_the_window_names_are_accepted() {
        assert_eq!(parse_args(Vec::new()).unwrap(), Command::Serve);
        assert_eq!(
            parse_args(vec!["settings".into()]).unwrap(),
            Command::Settings { minimized: false }
        );
        assert_eq!(
            parse_args(vec!["settings".into(), "minimized".into()]).unwrap(),
            Command::Settings { minimized: true }
        );
        assert_eq!(
            parse_args(vec!["about".into(), "minimized".into()]).unwrap(),
            Command::About { minimized: true }
        );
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
    fn approval_settings_reach_the_a11y_driver() {
        let cfg = RunConfig::default();
        assert_eq!(cfg.approval_timeout, Duration::from_secs(120));
        assert_eq!(cfg.sequence_approval, SequenceApproval::AtStart);
        let mut s = Settings::default();
        s.run.approval_timeout_secs = 30;
        s.run.sequence_approval = SequenceApproval::PerStep;
        let driver = RunConfig::from_settings(&s).a11y_driver();
        assert_eq!(driver.approval_timeout(), Duration::from_secs(30));
        assert_eq!(format!("{:?}", driver.approval_mode()), "PerStep");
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
