//! `hf-gui`: the handsfree tray and its windows (Settings, About, Help).
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop.

mod about;
mod app;
mod help;
mod settings_dialog;
mod systray;

pub use app::{run, GuiError};
