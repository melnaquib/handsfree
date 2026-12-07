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
    /// The wait before / after each plan step, ms, that beats the plan's
    /// (`run.pre_step_delay_ms`, `run.post_step_delay_ms`).
    pub step_delays: (Option<u64>, Option<u64>),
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
            step_delays: (
                settings.run.pre_step_delay_ms,
                settings.run.post_step_delay_ms,
            ),
        }
    }

    /// The accessibility driver with this run's approval settings.
    #[must_use]
    pub fn a11y_driver(&self) -> A11yDriver {
        A11yDriver::with_approval(self.sequence_approval, self.approval_timeout)
            .with_step_delays(self.step_delays.0, self.step_delays.1)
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
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Run handsfree (no argument).
    Serve,
    /// Show the Settings window and exit (`handsfree test settings`; a test command to try the window
    /// without the tray, not a way to run the app's dialogs: the tray opens its own). `minimized`
    /// (`handsfree test settings minimized`) starts it minimized.
    Settings {
        /// Start minimized.
        minimized: bool,
    },
    /// Show the About window and exit (`handsfree test about`; a test command to try the window
    /// without the tray, not a way to run the app's dialogs: the tray opens its own). `minimized`
    /// (`handsfree test about minimized`) starts it minimized.
    About {
        /// Start minimized.
        minimized: bool,
    },
    /// Highlight a rectangle for a while and exit (`handsfree highlight X Y WIDTH HEIGHT
    /// [SECONDS] [--title TEXT] [--descr TEXT]`). Positions and sizes are screen pixels. It reaches
    /// the GNOME extension; the egui overlay lives in the tray app and cannot be reached from here.
    Highlight {
        /// Left edge.
        x: i32,
        /// Top edge.
        y: i32,
        /// Width.
        width: i32,
        /// Height.
        height: i32,
        /// How long it stays; `None` is the default from the settings.
        seconds: Option<f32>,
        /// Title, if any.
        title: Option<String>,
        /// Description, if any.
        descr: Option<String>,
    },
    /// Install the GNOME highlight extension and exit (`handsfree doctor`).
    Doctor,
}

/// Read the arguments of `highlight`: four whole numbers, an optional duration in seconds, and the
/// options `--title TEXT` and `--descr TEXT` in any order after the numbers.
fn parse_highlight<I: Iterator<Item = String>>(args: I) -> Result<Command, StartError> {
    let usage = |text: String| StartError::HighlightUsage(text);
    let mut args = args.peekable();
    let whole = |name: &str, args: &mut std::iter::Peekable<I>| match args.next() {
        Some(text) => text
            .parse::<i32>()
            .map_err(|_| usage(format!("{name} is not a whole number: {text}"))),
        None => Err(usage(format!("{name} is missing"))),
    };
    let x = whole("X", &mut args)?;
    let y = whole("Y", &mut args)?;
    let width = whole("WIDTH", &mut args)?;
    let height = whole("HEIGHT", &mut args)?;
    let seconds = match args.next_if(|a| !a.starts_with("--")) {
        Some(text) => Some(
            text.parse::<f32>()
                .map_err(|_| usage(format!("SECONDS is not a number: {text}")))?,
        ),
        None => None,
    };
    let (mut title, mut descr) = (None, None);
    while let Some(option) = args.next() {
        let slot = match option.as_str() {
            "--title" => &mut title,
            "--descr" => &mut descr,
            other => return Err(usage(format!("unknown option {other}"))),
        };
        *slot = Some(
            args.next()
                .ok_or_else(|| usage(format!("{option} needs a text")))?,
        );
    }
    Ok(Command::Highlight {
        x,
        y,
        width,
        height,
        seconds,
        title,
        descr,
    })
}

/// Parse the command line (without the program name). There are no options; the only arguments
/// are `doctor`, `highlight` with its numbers, and the test commands `test settings` and
/// `test about` (each may be followed by `minimized`). The old top-level `settings` and `about`
/// are unknown arguments.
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
        Some("test") => match args.next().as_deref() {
            Some("settings") => Ok(Command::Settings {
                minimized: args.next().as_deref() == Some("minimized"),
            }),
            Some("about") => Ok(Command::About {
                minimized: args.next().as_deref() == Some("minimized"),
            }),
            Some(other) => Err(StartError::UnknownArgument(format!("test {other}"))),
            None => Err(StartError::UnknownArgument("test".to_string())),
        },
        Some("highlight") => parse_highlight(args),
        Some("doctor") => Ok(Command::Doctor),
        Some(arg) => Err(StartError::UnknownArgument(arg.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_serves_and_the_test_commands_are_accepted() {
        let args = |a: &[&str]| parse_args(a.iter().map(|s| (*s).to_string()));
        assert_eq!(args(&[]).unwrap(), Command::Serve);
        assert_eq!(
            args(&["test", "settings"]).unwrap(),
            Command::Settings { minimized: false }
        );
        assert_eq!(
            args(&["test", "settings", "minimized"]).unwrap(),
            Command::Settings { minimized: true }
        );
        assert_eq!(
            args(&["test", "about"]).unwrap(),
            Command::About { minimized: false }
        );
        assert_eq!(
            args(&["test", "about", "minimized"]).unwrap(),
            Command::About { minimized: true }
        );
        assert_eq!(args(&["doctor"]).unwrap(), Command::Doctor);
    }

    #[test]
    fn the_old_top_level_window_commands_are_unknown() {
        for old in [["settings"], ["about"]] {
            let err = parse_args(old.iter().map(|s| (*s).to_string())).unwrap_err();
            assert!(
                matches!(&err, StartError::UnknownArgument(a) if a == old[0]),
                "{err}"
            );
        }
    }

    #[test]
    fn test_needs_a_known_window_name() {
        let err = parse_args(["test".to_string()]).unwrap_err();
        assert!(
            matches!(&err, StartError::UnknownArgument(a) if a == "test"),
            "{err}"
        );
        let err = parse_args(["test".to_string(), "status".to_string()]).unwrap_err();
        assert!(
            matches!(&err, StartError::UnknownArgument(a) if a == "test status"),
            "{err}"
        );
    }

    fn highlight(args: &[&str]) -> Result<Command, StartError> {
        parse_args(
            std::iter::once("highlight")
                .chain(args.iter().copied())
                .map(String::from),
        )
    }

    fn rect(command: Command) -> (i32, i32, i32, i32, Option<f32>) {
        match command {
            Command::Highlight {
                x,
                y,
                width,
                height,
                seconds,
                ..
            } => (x, y, width, height, seconds),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn highlight_takes_a_rectangle_and_an_optional_duration() {
        let plain = highlight(&["100", "200", "300", "150"]).unwrap();
        assert_eq!(rect(plain.clone()), (100, 200, 300, 150, None));
        assert!(matches!(
            plain,
            Command::Highlight {
                title: None,
                descr: None,
                ..
            }
        ));
        assert_eq!(
            rect(highlight(&["-10", "0", "5", "6", "1.5"]).unwrap()),
            (-10, 0, 5, 6, Some(1.5))
        );
    }

    #[test]
    fn highlight_takes_a_title_and_a_description_in_any_order() {
        let both = highlight(&[
            "1",
            "2",
            "3",
            "4",
            "--descr",
            "the button",
            "--title",
            "Save",
        ])
        .unwrap();
        assert_eq!(
            both,
            Command::Highlight {
                x: 1,
                y: 2,
                width: 3,
                height: 4,
                seconds: None,
                title: Some("Save".into()),
                descr: Some("the button".into()),
            }
        );
        let timed = highlight(&["1", "2", "3", "4", "2", "--title", "T"]).unwrap();
        assert_eq!(rect(timed.clone()).4, Some(2.0));
        assert!(matches!(timed, Command::Highlight { title: Some(t), .. } if t == "T"));
    }

    #[test]
    fn highlight_names_a_missing_or_bad_argument() {
        let err = highlight(&["1", "2", "3"]).unwrap_err();
        assert!(matches!(&err, StartError::HighlightUsage(m) if m.contains("HEIGHT")));
        let err = highlight(&["1", "two", "3", "4"]).unwrap_err();
        assert!(err.to_string().contains("Y is not a whole number: two"));
        assert!(highlight(&["1", "2", "3", "4", "soon"]).is_err());
        assert!(highlight(&["1", "2", "3.5", "4"]).is_err());
        assert!(highlight(&[]).is_err());
        let err = highlight(&["1", "2", "3", "4", "--title"]).unwrap_err();
        assert!(err.to_string().contains("--title needs a text"), "{err}");
        let err = highlight(&["1", "2", "3", "4", "--color", "red"]).unwrap_err();
        assert!(err.to_string().contains("unknown option --color"), "{err}");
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
