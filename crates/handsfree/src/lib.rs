//! `handsfree`: one executable that serves MCP and starts the GUI.

pub mod about;
pub mod app;
pub mod approval;
pub mod approval_bridge;
pub mod config;
pub mod egui_gui;
pub mod error;
pub mod gui;
pub mod help;
pub mod http;
pub mod logging;
pub mod menu;
pub mod run;
pub mod run_control;
pub mod settings;
pub mod settings_dialog;
pub mod stdio;
pub mod tray;
#[cfg(hf_tray)]
pub mod tray_backend;

pub use config::parse_args;
pub use config::RunConfig;
pub use error::StartError;
pub use gui::{start_gui, GuiError, GuiLauncher, GuiOutcome, PlaceholderGui};
pub use http::{start_mcp_http, HttpHandle};
pub use run::{run, run_with, start_servers, Servers, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
pub use stdio::start_mcp_stdio;
