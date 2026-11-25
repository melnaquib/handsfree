//! `hf-gui`: the handsfree tray, its windows and dialogs.
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop. Other code asks the
//! human through [`Dialogs`], and only the GUI can answer.

mod about;
mod app;
pub mod dialog;
mod help;
mod settings_dialog;
mod systray;

pub use app::{run, GuiError};
pub use dialog::{channel, Answer, Button, DialogHost, Dialogs, Icon, Input, NoInput, Text};
