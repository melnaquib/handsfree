//! The `handsfree` executable. A plain `fn main`: the runtime is built inside
//! `run`, so this thread stays free for the future GUI.

use handsfree::logging::{self, RunId};
use handsfree::{parse_args, run, PlaceholderGui, EXIT_FAILURE, EXIT_USAGE};
use std::process::ExitCode;

fn main() -> ExitCode {
    let cfg = match parse_args(std::env::args().skip(1)) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("handsfree: {err}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let run_id = RunId::new();
    if let Err(err) = logging::init(&run_id) {
        eprintln!("handsfree: {err}");
        return ExitCode::from(EXIT_FAILURE);
    }
    let span = logging::root_span(&run_id);
    ExitCode::from(run(&cfg, &span, &PlaceholderGui))
}
