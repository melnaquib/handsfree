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
#[derive(Debug, Clone, Copy, PartialEq)]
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
    /// Show the click-through highlight overlay and exit (`handsfree highlight X Y WIDTH HEIGHT
    /// [SECONDS]`). Positions and sizes are screen points.
    Highlight {
        /// Left edge.
        x: f32,
        /// Top edge.
        y: f32,
        /// Width.
        width: f32,
        /// Height.
        height: f32,
        /// How long it stays.
        seconds: f32,
    },
    /// Install the GNOME highlight extension and exit (`handsfree doctor`).
    Doctor,
}

/// How long the highlight stays when no duration is given.
pub const DEFAULT_HIGHLIGHT_SECONDS: f32 = 3.0;

/// Read the arguments of `highlight`: four numbers and an optional duration.
fn parse_highlight<I: Iterator<Item = String>>(mut args: I) -> Result<Command, StartError> {
    let mut number = |name: &str, default: Option<f32>| match args.next() {
        Some(text) => text
            .parse::<f32>()
            .map_err(|_| StartError::HighlightUsage(format!("{name} is not a number: {text}"))),
        None => default.ok_or_else(|| StartError::HighlightUsage(format!("{name} is missing"))),
    };
    Ok(Command::Highlight {
        x: number("X", None)?,
        y: number("Y", None)?,
        width: number("WIDTH", None)?,
        height: number("HEIGHT", None)?,
        seconds: number("SECONDS", Some(DEFAULT_HIGHLIGHT_SECONDS))?,
    })
}

/// Parse the command line (without the program name). There are no options; the only arguments
/// are the window names `settings` and `about`, `doctor`, and `highlight` with its numbers.
///
/// # Errors
/// [`StartError::UnknownArgument`] naming the first argument, or [`StartError::HighlightUsage`]
/// for a missing or non-numeric `highlight` argument.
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
        Some("highlight") => parse_highlight(args),
        Some("doctor") => Ok(Command::Doctor),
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
        assert_eq!(parse_args(vec!["doctor".into()]).unwrap(), Command::Doctor);
    }

    fn highlight(args: &[&str]) -> Result<Command, StartError> {
        parse_args(
            std::iter::once("highlight")
                .chain(args.iter().copied())
                .map(String::from),
        )
    }

    #[test]
    fn highlight_takes_a_rectangle_and_an_optional_duration() {
        assert_eq!(
            highlight(&["100", "200", "300", "150"]).unwrap(),
            Command::Highlight {
                x: 100.0,
                y: 200.0,
                width: 300.0,
                height: 150.0,
                seconds: DEFAULT_HIGHLIGHT_SECONDS
            }
        );
        assert_eq!(
            highlight(&["-10", "0", "5.5", "6", "1.5"]).unwrap(),
            Command::Highlight {
                x: -10.0,
                y: 0.0,
                width: 5.5,
                height: 6.0,
                seconds: 1.5
            }
        );
    }

    #[test]
    fn highlight_names_a_missing_or_bad_argument() {
        let err = highlight(&["1", "2", "3"]).unwrap_err();
        assert!(matches!(&err, StartError::HighlightUsage(m) if m.contains("HEIGHT")));
        let err = highlight(&["1", "two", "3", "4"]).unwrap_err();
        assert!(err.to_string().contains("Y is not a number: two"));
        assert!(highlight(&["1", "2", "3", "4", "soon"]).is_err());
        assert!(highlight(&[]).is_err());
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
