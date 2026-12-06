//! `hf-gui`: the handsfree tray, its windows and message dialogs.
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop. Other code asks the
//! human through [`ask`] and [`confirm`].
//!
//! The tray is one process and each window (Settings, About) is another: the tray starts
//! `handsfree settings` or `handsfree about`. A window is an ordinary visible window that ends when
//! it is closed, because on Wayland a hidden or minimized window is never redrawn, so it could not
//! be asked to come back.
//!
//! The highlight overlay is the exception: it is one hidden, click-through window inside the tray
//! process, driven by [`highlight_show`] and [`highlight_hide`] (see `overlay.rs`).

mod about;
mod app;
mod dialog;
mod highlight;
#[cfg(target_os = "linux")]
mod mainloop;
mod overlay;
mod settings_dialog;
#[cfg(target_os = "linux")]
mod systray;

pub use app::{about_window, settings_window, GuiError};
pub use dialog::{
    ask, confirm, pick_file, pick_files, save_file, MessageButtons, MessageDialogResult,
    MessageLevel,
};
pub use dialog::{ask_async, confirm_async};
pub use highlight::highlight_supported;
pub use overlay::{
    highlight_hide, highlight_show, OverlayItem, MAX_DESCR_CHARS, MAX_ITEMS, MAX_TITLE_CHARS,
};

/// Show the tray and block until the user chooses Quit. Call it on the main thread: egui (the
/// highlight overlay window) runs there and the tray runs on a thread of its own (Linux only for now;
/// other platforms get an error).
///
/// # Errors
/// The tray could not start (no display, no tray host, or an unsupported platform).
pub fn run() -> Result<(), GuiError> {
    #[cfg(target_os = "linux")]
    let result = mainloop::run();
    #[cfg(not(target_os = "linux"))]
    let result = Err(GuiError(
        "the tray is only supported on Linux so far".to_string(),
    ));
    result
}
