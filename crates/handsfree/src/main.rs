//! The `handsfree` executable. A plain `fn main`: the runtime is built inside
//! `run`, so this thread stays free for the future GUI.

use handsfree::highlight::{HighlightError, Item, Overlay, Rect};
use handsfree::logging::{self, RunId};
use handsfree::{parse_args, run, Command, RunConfig, EXIT_FAILURE, EXIT_USAGE};
use hf_config::{settings_path, Settings};
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    match parse_args(std::env::args().skip(1)) {
        Ok(Command::Serve) => {}
        Ok(Command::Doctor) => return run_doctor(),
        Ok(Command::Highlight {
            x,
            y,
            width,
            height,
            seconds,
            title,
            descr,
        }) => return run_highlight([x, y, width, height], seconds, title, descr),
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

/// `handsfree test settings` and `test about`: one window of its own process, then exit. For
/// testing the windows without the tray only; the tray never starts them.
#[cfg(feature = "gui")]
fn show_window(window: Command) -> ExitCode {
    let shown = match window {
        Command::About { minimized } => hf_gui::about_window(minimized),
        Command::Settings { minimized } => hf_gui::settings_window(minimized),
        Command::Serve | Command::Doctor | Command::Highlight { .. } => return ExitCode::SUCCESS,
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

/// `handsfree highlight X Y WIDTH HEIGHT [SECONDS] [--title TEXT] [--descr TEXT]`: highlight one
/// rectangle, wait for the duration, hide it, and exit. It reaches the GNOME extension; elsewhere
/// it says why it cannot draw (the egui overlay lives in the tray app).
fn run_highlight(
    rect: [i32; 4],
    seconds: Option<f32>,
    title: Option<String>,
    descr: Option<String>,
) -> ExitCode {
    let fail = |message: String, code: u8| {
        eprintln!("handsfree: {message}");
        ExitCode::from(code)
    };
    let settings = match Settings::load() {
        Ok(settings) => settings,
        Err(err) => return fail(err.to_string(), EXIT_FAILURE),
    };
    let duration = match seconds {
        None => None,
        Some(s) => match Duration::try_from_secs_f32(s) {
            Ok(d) if !d.is_zero() => Some(d),
            _ => return fail("SECONDS must be greater than zero".to_string(), EXIT_USAGE),
        },
    };
    let [x, y, w, h] = rect;
    let rect = match Rect::new(x, y, w, h) {
        Ok(rect) => rect,
        Err(err @ HighlightError::EmptyRect { .. }) => return fail(err.to_string(), EXIT_USAGE),
        Err(err) => return fail(err.to_string(), EXIT_FAILURE),
    };
    let mut item = Item::new(rect);
    item.title = title;
    item.descr = descr;
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    let overlay = Overlay::detect(desktop.as_deref(), settings.highlight.style());
    if let Err(err) = overlay.try_show(&[item], duration) {
        return fail(err.to_string(), EXIT_FAILURE);
    }
    std::thread::sleep(duration.unwrap_or(overlay.style().default_duration));
    // The extension's own timer has hidden it already; this makes the exit tidy either way.
    let _ = overlay.hide();
    ExitCode::SUCCESS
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
