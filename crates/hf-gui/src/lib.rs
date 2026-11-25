//! `hf-gui`: the handsfree tray, its windows and dialogs.
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop. Other code asks the
//! human through [`ask`] and [`confirm`], and only the GUI can answer.

mod about;
mod app;
mod dialog;
mod help;
mod settings_dialog;
mod systray;

pub use app::{run, GuiError};
pub use dialog::{
    ask, confirm, Answer, Icon, Input, NoInput, Text, BUTTON_CANCEL, BUTTON_NO, BUTTON_OK,
    BUTTON_YES,
};
