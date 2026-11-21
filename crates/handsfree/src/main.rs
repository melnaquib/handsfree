//! The `handsfree` executable. A plain `fn main`: the runtime is built inside
//! `run`, so this thread stays free for the future GUI.

use handsfree::egui_gui::EguiGui;
use handsfree::logging::{self, RunId};
use handsfree::settings::{settings_path, Settings};
use handsfree::{parse_args, run, RunConfig, EXIT_FAILURE, EXIT_USAGE};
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
    ExitCode::from(run(&cfg, &span, &EguiGui::new(settings, path)))
}
