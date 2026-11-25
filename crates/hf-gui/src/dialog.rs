//! Message dialogs for code that needs a human: [`ask`] and the yes/no shortcut [`confirm`].
//!
//! They are native OS message boxes (`rfd`), so any thread can call them and block for the
//! answer. Anything that is not an explicit Yes is not a yes: a timeout and a closed box are
//! `false` in [`confirm`]. There is no text input.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub use rfd::{MessageButtons, MessageDialogResult, MessageLevel};

/// Run `show` and wait for its result. `None` means `timeout` passed first. The box that was
/// opened cannot be dismissed from here, so it stays on screen and its late answer is ignored.
fn wait<R: Send + 'static>(
    show: impl FnOnce() -> R + Send + 'static,
    timeout: Option<Duration>,
) -> Option<R> {
    let Some(timeout) = timeout else {
        return Some(show());
    };
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(show());
    });
    rx.recv_timeout(timeout).ok()
}

/// Show a message box and block until it is answered. `None`: nobody answered within `timeout`.
#[must_use]
pub fn ask(
    title: &str,
    message: &str,
    level: MessageLevel,
    buttons: MessageButtons,
    timeout: Option<Duration>,
) -> Option<MessageDialogResult> {
    let dialog = rfd::MessageDialog::new()
        .set_title(title)
        .set_description(message)
        .set_level(level)
        .set_buttons(buttons);
    wait(move || dialog.show(), timeout)
}

/// A Yes/No question. Only a press of Yes is `true`; No, a closed box and a timeout are `false`.
#[must_use]
pub fn confirm(title: &str, message: &str, level: MessageLevel, timeout: Option<Duration>) -> bool {
    ask(title, message, level, MessageButtons::YesNo, timeout) == Some(MessageDialogResult::Yes)
}

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
