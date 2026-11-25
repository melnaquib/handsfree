//! `hf-gui`: the handsfree tray, its windows and message dialogs.
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop. Other code asks the
//! human through [`ask`] and [`confirm`].

mod about;
mod app;
mod brand;
mod dialog;
mod settings_dialog;
mod systray;

pub use app::{run, GuiError};
pub use dialog::{ask, confirm, MessageButtons, MessageDialogResult, MessageLevel};
