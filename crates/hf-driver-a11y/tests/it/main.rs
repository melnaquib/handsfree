//! The integration tests of the accessibility driver, in one test binary: each file in `tests/` would
//! be a binary of its own, about 650 MB of debug info to link and write, and a full test run would
//! write them all. `async_steps.rs` and `human_steps_installed.rs` stay apart: they install the
//! dialogs, which are process-wide.

mod approval_settings;
mod clipboard_steps;
mod common_steps;
mod coord_hooks;
mod do_run_steps;
mod middleware_via_server;
mod press_key;
mod run_cxt;
mod run_end;
mod steps;
mod target;
mod tools;
mod windows;
