//! The HTTP integration tests of the app, in one test binary. `logging.rs`, `process.rs` and
//! `highlight_dbus.rs` stay apart: they set process-wide state (the log subscriber, the bus).

mod http_serve;
mod run_over_http;
