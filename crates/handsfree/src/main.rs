//! The `handsfree` executable. A plain `fn main`: the runtime is built inside
//! `run`, so this thread stays free for the future GUI.

use handsfree::logging::{self, RunId};
use handsfree::{parse_args, run, Command, RunConfig, EXIT_FAILURE, EXIT_USAGE};
use hf_config::{settings_path, Settings};
use std::process::ExitCode;
#[cfg(feature = "gui")]
use std::time::Duration;

fn main() -> ExitCode {
    match parse_args(std::env::args().skip(1)) {
        Ok(Command::Serve) => {}
        Ok(Command::Doctor) => return run_doctor(),
        Ok(window) => return show_window(window),
        Err(err) => {
            eprintln!("handsfree: {err}");
            return ExitCode::from(EXIT_USAGE);
        }
    }
    let path = match settings_path() {
        Ok(path) => path,
        Err(err) => {
            eprintln!("handsfree: {err}");
            return ExitCode::from(EXIT_FAILURE);
        }
    };
    let settings = match Settings::load_from(&path) {
        Ok(settings) => settings,
        Err(err) => {
            eprintln!("handsfree: {err}");
            return ExitCode::from(EXIT_FAILURE);
        }
    };
    let cfg = RunConfig::from_settings(&settings);
    let run_id = RunId::new();
    if let Err(err) = logging::init(&run_id) {
        eprintln!("handsfree: {err}");
        return ExitCode::from(EXIT_FAILURE);
    }
    let span = logging::root_span(&run_id);
    ExitCode::from(run(&cfg, &span, launcher().as_deref()))
}

/// The tray, when this build has a GUI.
#[cfg(feature = "gui")]
fn launcher() -> Option<Box<dyn handsfree::GuiLauncher>> {
    Some(Box::new(handsfree::EguiGui))
}

#[cfg(not(feature = "gui"))]
fn launcher() -> Option<Box<dyn handsfree::GuiLauncher>> {
    None
}

/// `handsfree settings`, `about` and `highlight`: one window, then exit.
#[cfg(feature = "gui")]
fn show_window(window: Command) -> ExitCode {
    let shown = match window {
        Command::About { minimized } => hf_gui::about_window(minimized),
        Command::Settings { minimized } => hf_gui::settings_window(minimized),
        Command::Highlight {
            x,
            y,
            width,
            height,
            seconds,
        } => {
            // A negative, NaN or huge duration becomes zero, which the overlay refuses.
            let duration = Duration::try_from_secs_f32(seconds).unwrap_or_default();
            hf_gui::highlight_window(x, y, width, height, duration)
        }
        Command::Serve | Command::Doctor => return ExitCode::SUCCESS,
    };
    match shown {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("handsfree: {err}");
            ExitCode::from(EXIT_FAILURE)
        }
    }
}

#[cfg(not(feature = "gui"))]
fn show_window(_: Command) -> ExitCode {
    eprintln!("handsfree: this build has no GUI");
    ExitCode::from(EXIT_USAGE)
}

/// `handsfree doctor`: install the GNOME highlight extension and print what was done.
fn run_doctor() -> ExitCode {
    match handsfree::doctor::run_doctor() {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("handsfree: {err}");
            ExitCode::from(EXIT_FAILURE)
        }
    }
}
