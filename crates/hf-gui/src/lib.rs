//! `hf-gui`: the handsfree tray, its windows and message dialogs.
//!
//! The GUI controls handsfree itself; it adds no way to act on the desktop. Other code asks the
//! human through [`ask`] and [`confirm`].
//!
//! With the tray running there is one process and one egui event loop, on the main thread (the tray's
//! GTK loop is on a thread of its own). Settings and About are viewports of that loop, opened by
//! messages from the tray menu (see `mainloop.rs`, `windows.rs`). Dialogs never run in another
//! process: if the egui window cannot be used they are unavailable and that is logged.
//! `handsfree test settings` and `handsfree test about` are test commands that run the windows
//! standalone, without the tray; the tray never uses them. The run log shown by the Status window is kept by [`log_push`].
//!
//! The highlight overlay is one hidden, click-through window of the same loop, driven by [`highlight_show`] and [`highlight_hide`] (see `overlay.rs`).

mod about;
mod app;
mod dialog;
mod highlight;
mod log;
#[cfg(target_os = "linux")]
mod mainloop;
mod overlay;
mod settings_dialog;
#[cfg(target_os = "linux")]
mod status;
#[cfg(target_os = "linux")]
mod systray;
#[cfg(target_os = "linux")]
mod windows;

pub use app::{about_window, settings_window, GuiError};
pub use dialog::{
    ask, confirm, pick_file, pick_files, save_file, MessageButtons, MessageDialogResult,
    MessageLevel,
};
pub use dialog::{ask_async, confirm_async};
pub use highlight::highlight_supported;
pub use log::{
    log_push, log_snapshot, LogLevel, LogLine, LogRing, LOG_CAPACITY, MAX_MESSAGE_CHARS,
};
pub use overlay::{
    highlight_hide, highlight_show, OverlayItem, MAX_DESCR_CHARS, MAX_ITEMS, MAX_TITLE_CHARS,
};

#[cfg(target_os = "linux")]
pub use mainloop::{set_highlight_test, HighlightTest};

/// What the tray's "Highlight test" runs; other platforms have no tray yet, so it is never called.
#[cfg(not(target_os = "linux"))]
pub type HighlightTest = std::sync::Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

/// Install what the tray's "Highlight test" runs (no tray on this platform yet: it is ignored).
#[cfg(not(target_os = "linux"))]
pub fn set_highlight_test(_callback: HighlightTest) {}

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
