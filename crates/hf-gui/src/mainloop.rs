//! The GUI's threads (Linux). egui/eframe runs on the main thread, as winit wants; GTK (the tray) runs
//! on a thread of its own, the pattern of the `tray-icon` egui example. The tray never touches
//! egui: its menu entries send a [`UiMsg`] over a channel and wake the egui window, whose frame
//! handles the message on the main thread.
//!
//! - Quit ends the loop, [`run`] returns and handsfree stops.
//! - Status, Settings and About are ALWAYS egui viewports of this one loop (see `windows.rs`): dialogs
//!   never run in another process, and the tray never starts a child process. No second winit event
//!   loop is needed. A second click focuses the open window; closing a window ends only that window.
//!   The root window of the loop is the hidden overlay window where the overlay works (X11) and,
//!   where it does not (Wayland), a real, visible "handsfree status" window showing the run log (an
//!   experiment: a transparent 1x1 root was rejected by a GNOME 50 compositor; see ADR 0008).
//!   Closing the status window only minimizes it (the loop must go on for the dialogs); Wayland lets
//!   a client minimize itself but not restore itself, so Status then only requests attention.
//! - If the egui window cannot start or ends, an ERROR with the reason is logged, the tray and the
//!   server keep running, and each dialog entry logs a WARN that dialogs are unavailable
//!   ([`NoWindowsHost`]). Nothing is spawned.
//! - "Highlight test" calls the callback the host installed with [`set_highlight_test`] (handsfree
//!   supplies one that goes through its platform-aware `Overlay`: the GNOME extension on GNOME, the
//!   egui overlay elsewhere). hf-gui cannot depend on handsfree, and drawing with egui directly
//!   always failed on Wayland. A failing or panicking callback is a warning, never a stop.
//! - If the tray thread fails to start or panics, a message says so; [`run`] returns the error,
//!   which the caller logs, instead of leaving a dead tray behind.
//! - Every failure to open a window is logged as a warning with its reason, and the tray keeps
//!   running.
//!
//! On other platforms the tray is a stub (see `lib.rs`). The message handling is covered by tests
//! with fakes and the window state by tests with a headless harness; the threads, GTK and the real
//! windows are not (they need a desktop).

use crate::app::GuiError;
use crate::highlight::highlight_supported;
use crate::overlay::{run_on_main, wake_ui, UiLoop};
use crate::windows::{Opened, Window, Windows};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// What the tray thread asks of the main thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UiMsg {
    /// Stop handsfree.
    Quit,
    /// Open a window, or focus it when it is already open.
    Open(Window),
    /// Show the demo highlight.
    HighlightTest,
    /// The tray thread ended: `Ok` when its loop returned, `Err` with the reason when it failed to
    /// start or panicked.
    TrayEnded(Result<(), String>),
}

/// What handling a message needs from the outside world.
pub(crate) trait Host: Send {
    /// Open `window`, or focus it when it is already open; `minimized` is for a new window.
    fn open(&mut self, window: Window, minimized: bool) -> Opened;
    /// Show the demo highlight.
    fn highlight_test(&mut self);
}

/// Whether the loop goes on.
#[derive(Debug)]
pub(crate) enum Flow {
    /// Keep handling messages.
    Continue,
    /// Stop with this result.
    Stop(Result<(), GuiError>),
}

/// Handle one message.
pub(crate) fn dispatch(msg: UiMsg, host: &mut dyn Host) -> Flow {
    match msg {
        UiMsg::Quit => Flow::Stop(Ok(())),
        UiMsg::Open(args) => {
            host.open(args, false);
            Flow::Continue
        }
        UiMsg::HighlightTest => {
            host.highlight_test();
            Flow::Continue
        }
        UiMsg::TrayEnded(Err(why)) => Flow::Stop(Err(GuiError(format!("system tray: {why}")))),
        UiMsg::TrayEnded(Ok(())) => Flow::Stop(Err(GuiError(
            "system tray: its loop ended unexpectedly".to_string(),
        ))),
    }
}

/// Send a message to the main thread and wake the egui window to handle it.
pub(crate) fn send(tx: &Sender<UiMsg>, msg: UiMsg) {
    if tx.send(msg).is_ok() {
        wake_ui();
    }
}

/// Reports the end of the tray thread, also when it panics (the guard is dropped while unwinding).
struct EndGuard {
    tx: Sender<UiMsg>,
    done: bool,
}

impl Drop for EndGuard {
    fn drop(&mut self) {
        if !self.done {
            tracing::error!("the tray thread panicked");
            send(
                &self.tx,
                UiMsg::TrayEnded(Err("the tray thread panicked".to_string())),
            );
        }
    }
}

/// Whether there is a display to open windows on (X11 or Wayland).
pub(crate) fn has_display() -> bool {
    ["DISPLAY", "WAYLAND_DISPLAY"]
        .iter()
        .any(|v| std::env::var(v).is_ok_and(|s| !s.is_empty()))
}

/// What the tray's "Highlight test" runs: shows a test rectangle and reports why it could not.
pub type HighlightTest = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

static HIGHLIGHT_TEST: Mutex<Option<HighlightTest>> = Mutex::new(None);

/// Install what the tray's "Highlight test" entry runs (the host does this before [`crate::run`]).
/// It runs on a thread of its own, so a slow D-Bus call never blocks the window. `Err(reason)` is
/// logged as a warning.
pub fn set_highlight_test(callback: HighlightTest) {
    *lock(&HIGHLIGHT_TEST) = Some(callback);
}

/// Run the highlight test callback on a thread of its own. A missing callback, an `Err` and a panic
/// are each a warning with the reason; none of them stops the loop. Returns the thread so a test
/// can wait for it.
pub(crate) fn run_highlight_test(
    callback: Option<HighlightTest>,
) -> Option<std::thread::JoinHandle<()>> {
    let Some(callback) = callback else {
        tracing::warn!("the highlight test could not run: the host installed no highlight");
        return None;
    };
    let spawned = std::thread::Builder::new()
        .name("handsfree-highlight-test".to_string())
        .spawn(move || {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| callback())) {
                Ok(Ok(())) => {}
                Ok(Err(why)) => tracing::warn!("the highlight test could not be shown: {why}"),
                Err(_) => tracing::warn!("the highlight test failed: it panicked"),
            }
        });
    match spawned {
        Ok(handle) => Some(handle),
        Err(e) => {
            tracing::warn!("the highlight test could not start: {e}");
            None
        }
    }
}

/// The installed highlight test, if any.
fn installed_highlight_test() -> Option<HighlightTest> {
    lock(&HIGHLIGHT_TEST).clone()
}

/// Opens the windows in the egui loop.
struct GuiHost {
    windows: Arc<Mutex<Windows>>,
}

impl Host for GuiHost {
    fn open(&mut self, window: Window, minimized: bool) -> Opened {
        let opened = lock(&self.windows).open(window, minimized);
        wake_ui();
        opened
    }

    fn highlight_test(&mut self) {
        run_highlight_test(installed_highlight_test());
    }
}

/// The host when there is no egui window (no display, or it failed or ended): every dialog request
/// logs a warning that dialogs are unavailable, with the reason. Nothing is spawned: dialogs never
/// run in another process.
pub(crate) struct NoWindowsHost {
    reason: String,
}

impl NoWindowsHost {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl Host for NoWindowsHost {
    fn open(&mut self, window: Window, _minimized: bool) -> Opened {
        tracing::warn!(
            "the {window:?} window is unavailable: dialogs need the egui window ({})",
            self.reason
        );
        Opened::Failed
    }

    fn highlight_test(&mut self) {
        run_highlight_test(installed_highlight_test());
    }
}

/// Run the GUI until Quit: the tray on a thread of its own, egui on the calling thread, which must
/// be the main thread.
///
/// # Errors
/// The tray could not start or died (no display, no tray host, a panic).
pub(crate) fn run() -> Result<(), GuiError> {
    let (tx, rx) = channel();
    let rx: Arc<Mutex<Receiver<UiMsg>>> = Arc::new(Mutex::new(rx));
    let tray_tx = tx.clone();
    std::thread::Builder::new()
        .name("handsfree-tray".to_string())
        .spawn(move || {
            let mut guard = EndGuard {
                tx: tray_tx.clone(),
                done: false,
            };
            let result = crate::systray::run(&tray_tx).map_err(|e| e.to_string());
            guard.done = true;
            send(&tray_tx, UiMsg::TrayEnded(result));
        })
        .map_err(|e| GuiError(format!("the tray thread could not start: {e}")))?;

    let reason = if has_display() {
        // Where the overlay is unsupported (Wayland) the root window is the status window.
        let root_is_status = highlight_supported().is_err();
        let windows = Arc::new(Mutex::new(Windows::new(root_is_status)));
        let host: Arc<Mutex<dyn Host>> = Arc::new(Mutex::new(GuiHost {
            windows: Arc::clone(&windows),
        }));
        // The About window is there from the start, minimized, so it is in the dock. Not where the
        // root is the status window (Wayland): a minimized window cannot be restored there.
        if !root_is_status {
            lock(&host).open(Window::About, true);
        }
        let ui_loop = UiLoop {
            rx: Arc::clone(&rx),
            host,
            windows,
            result: Arc::new(Mutex::new(None)),
        };
        if let Some(ended) = run_on_main(ui_loop) {
            return ended;
        }
        "the egui window could not start or ended; see the log above"
    } else {
        "there is no display for the egui window"
    };
    tracing::error!(
        "dialogs are unavailable ({reason}); the tray and the server keep running, and Settings, About and Status will only log a warning"
    );
    // No egui window: handle the messages here. Nothing is ever spawned for a dialog.
    let mut host = NoWindowsHost::new(reason);
    loop {
        let msg = lock(&rx).recv();
        let Ok(msg) = msg else {
            return Err(GuiError("the tray thread is gone".to_string()));
        };
        if let Flow::Stop(result) = dispatch(msg, &mut host) {
            return result;
        }
    }
}

fn lock<T: ?Sized>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
#[path = "mainloop_tests.rs"]
mod tests;
