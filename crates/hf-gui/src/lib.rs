//! `hf-gui`: the handsfree window, its dialogs and the system tray.
//!
//! The window controls handsfree itself; it adds no way to act on the desktop. Other code asks
//! the human through [`Dialogs`], and only the window can answer.

pub mod about;
pub mod app;
pub mod dialog;
pub mod help;
pub mod launch;
pub mod settings_dialog;
pub mod systray;

pub use dialog::{
    channel, Answer, Button, DialogApprover, DialogHost, Dialogs, Icon, Input, NoInput, Password,
    Text,
};
pub use launch::{run, GuiError};
