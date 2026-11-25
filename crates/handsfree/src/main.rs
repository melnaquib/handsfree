//! The `handsfree` executable. A plain `fn main`: the runtime is built inside
//! `run`, so this thread stays free for the future GUI.

use handsfree::logging::{self, RunId};
use handsfree::{parse_args, run, RunConfig, EXIT_FAILURE, EXIT_USAGE};
use hf_config::{settings_path, Settings};
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(err) = parse_args(std::env::args().skip(1)) {
        eprintln!("handsfree: {err}");
        return ExitCode::from(EXIT_USAGE);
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
    ExitCode::from(run(&cfg, &span, launcher(settings, path).as_deref()))
}

/// The window, when this build has one.
#[cfg(feature = "gui")]
fn launcher(
    settings: Settings,
    path: std::path::PathBuf,
) -> Option<Box<dyn handsfree::GuiLauncher>> {
    // The `Dialogs` handle goes to the run engine once it exists; only the window holds the
    // host, so only the human can answer.
    let (_dialogs, host) = hf_gui::channel();
    Some(Box::new(handsfree::EguiGui::new(settings, path, host)))
}

#[cfg(not(feature = "gui"))]
fn launcher(_: Settings, _: std::path::PathBuf) -> Option<Box<dyn handsfree::GuiLauncher>> {
    None
}
