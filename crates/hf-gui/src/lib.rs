//! `hf-gui`: the handsfree tray, its windows and message dialogs.
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop. Other code asks the
//! human through [`ask`] and [`confirm`].
//!
//! The tray is one process and each window (Settings, About) is another: the tray starts
//! `handsfree settings` or `handsfree about`. A window is an ordinary visible window that ends when
//! it is closed, because on Wayland a hidden or minimized window is never redrawn, so it could not
//! be asked to come back.

mod about;
mod app;
mod dialog;
mod highlight;
mod settings_dialog;
#[cfg(target_os = "linux")]
mod systray;

pub use app::{about_window, settings_window, GuiError};
pub use dialog::{
    ask, confirm, pick_file, pick_files, save_file, MessageButtons, MessageDialogResult,
    MessageLevel,
};
pub use dialog::{ask_async, confirm_async};
pub use highlight::{highlight_supported, highlight_window};

/// Show the tray and block until the user chooses Quit.
///
/// # Errors
/// The tray could not start (no display, no tray host, or an unsupported platform).
pub fn run() -> Result<(), GuiError> {
    #[cfg(target_os = "linux")]
    let result = systray::run().map_err(|e| GuiError(e.to_string()));
    #[cfg(not(target_os = "linux"))]
    let result = Err(GuiError(
        "the tray is only supported on Linux so far".to_string(),
    ));
    result
}
