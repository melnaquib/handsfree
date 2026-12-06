//! `handsfree`: one executable that serves MCP and starts the GUI.

pub mod config;
pub mod doctor;
pub mod error;
pub mod gui;
pub mod highlight;
pub mod http;
pub mod logging;
pub mod run;
pub mod stdio;

pub use config::RunConfig;
pub use config::{parse_args, Command};
pub use error::StartError;
#[cfg(feature = "gui")]
pub use gui::EguiGui;
pub use gui::{start_gui, GuiError, GuiLauncher, GuiOutcome};
pub use http::{start_mcp_http, HttpHandle};
pub use run::{run, run_with, start_servers, Servers, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
pub use stdio::start_mcp_stdio;
