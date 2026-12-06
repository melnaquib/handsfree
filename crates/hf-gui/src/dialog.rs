//! Message dialogs for code that needs a human: [`ask`] and the yes/no shortcut [`confirm`].
//!
//! They are native OS message boxes (`rfd`), so any thread can call them and block for the
//! answer. Anything that is not an explicit Yes is not a yes: a timeout and a closed box are
//! `false` in [`confirm`]. There is no text input.
//!
//! File dialogs: [`pick_file`], [`pick_files`] and [`save_file`] are native open and save boxes
//! (`rfd::FileDialog`) with the same timeout. Their answer is `None` when the human cancelled
//! or nobody answered in time; the two are not told apart. They only return paths: nothing is
//! opened, created or written. Filters are plain `&[(&str, &[&str])]` pairs of a name and
//! extensions, for example `&[("Recording", &["json"])]`; no filters shows every file. Each also
//! takes an optional start directory, `Option<&Path>`: the folder the dialog opens in. `None` leaves
//! it to the OS; a folder that does not exist is passed on unchecked and the OS picks its own.

use std::path::{Path, PathBuf};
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

/// The bare extensions of one filter: whitespace, a leading `*.` or `.` and empty entries removed.
fn filter_extensions(extensions: &[&str]) -> Vec<String> {
    extensions
        .iter()
        .map(|e| e.trim())
        .map(|e| {
            e.strip_prefix("*.")
                .or_else(|| e.strip_prefix('.'))
                .unwrap_or(e)
        })
        .filter(|e| !e.is_empty())
        .map(str::to_owned)
        .collect()
}

/// A native file dialog with a title, filters and an optional start directory; a filter with no
/// usable extension is skipped. The directory is not checked.
fn file_dialog(
    title: &str,
    filters: &[(&str, &[&str])],
    start_dir: Option<&Path>,
) -> rfd::FileDialog {
    let dialog = filters.iter().fold(
        rfd::FileDialog::new().set_title(title),
        |dialog, (name, exts)| {
            let exts = filter_extensions(exts);
            if exts.is_empty() {
                dialog
            } else {
                dialog.add_filter(*name, &exts)
            }
        },
    );
    match start_dir {
        Some(dir) => dialog.set_directory(dir),
        None => dialog,
    }
}

/// Let the human choose one existing file, in `start_dir` when given (unchecked; the OS falls
/// back when it is missing). `None`: cancelled, or nobody answered within `timeout`. The dialog
/// itself cannot be shown in a test; it is only checked on a real desktop.
#[must_use]
pub fn pick_file(
    title: &str,
    filters: &[(&str, &[&str])],
    start_dir: Option<&Path>,
    timeout: Option<Duration>,
) -> Option<PathBuf> {
    let dialog = file_dialog(title, filters, start_dir);
    wait(move || dialog.pick_file(), timeout).flatten()
}

/// Let the human choose one or more existing files, in `start_dir` when given. `None`: cancelled,
/// or nobody answered within `timeout`. Not shown in tests, like [`pick_file`].
#[must_use]
pub fn pick_files(
    title: &str,
    filters: &[(&str, &[&str])],
    start_dir: Option<&Path>,
    timeout: Option<Duration>,
) -> Option<Vec<PathBuf>> {
    let dialog = file_dialog(title, filters, start_dir);
    wait(move || dialog.pick_files(), timeout).flatten()
}

/// Let the human choose where to save, starting from the suggested `file_name` (ignored when
/// empty) in `start_dir` when given. Returns only the path; the file is neither created nor
/// written, and the dialog's own overwrite warning is the only check. `None`: cancelled, or
/// nobody answered within `timeout`. Not shown in tests, like [`pick_file`].
#[must_use]
pub fn save_file(
    title: &str,
    file_name: &str,
    filters: &[(&str, &[&str])],
    start_dir: Option<&Path>,
    timeout: Option<Duration>,
) -> Option<PathBuf> {
    let mut dialog = file_dialog(title, filters, start_dir);
    if !file_name.is_empty() {
        dialog = dialog.set_file_name(file_name);
    }
    wait(move || dialog.save_file(), timeout).flatten()
}

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
