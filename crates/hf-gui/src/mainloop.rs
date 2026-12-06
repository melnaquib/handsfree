//! The GUI's threads (Linux). egui/eframe runs on the main thread, as winit wants; GTK (the tray) runs
//! on a thread of its own, the pattern of the `tray-icon` egui example. The tray never touches
//! egui: its menu entries send a [`UiMsg`] over a channel and wake the egui window, whose frame
//! handles the message on the main thread.
//!
//! - Quit ends the loop, [`run`] returns and handsfree stops.
//! - Settings and About open as egui viewports of the same loop (see `windows.rs`): no child
//!   process and no second winit event loop (the old reason for one process per window). A second
//!   click focuses the open window. Closing a window ends only that window.
//! - "Highlight test" shows one demo item in the overlay.
//! - If the tray thread fails to start or panics, a message says so; [`run`] returns the error,
//!   which the caller logs, instead of leaving a dead tray behind.
//!
//! The egui loop runs whenever there is a display: the root window is the hidden overlay window, or
//! (where the overlay is unsupported, as on Wayland, which never redraws a hidden window) a
//! transparent 1x1 one, so the viewports are drawn. With no display there is no window and the main
//! thread just handles the messages. On other platforms the tray is a stub (see `lib.rs`). The
//! message handling is covered by tests with a fake host and the window state by tests with a
//! headless harness; the threads, GTK and the real windows are not (they need a desktop).

use crate::app::GuiError;
use crate::overlay::{highlight_show, run_on_main, wake_ui, OverlayItem, UiLoop};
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

/// Opens the windows in the egui loop and shows the demo highlight.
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
        let style = hf_config::Settings::load()
            .map(|s| s.highlight)
            .unwrap_or_default()
            .style();
        let item = OverlayItem {
            x: 200,
            y: 200,
            w: 320,
            h: 160,
            title: "handsfree highlight".to_string(),
            descr: "This is the highlight test from the tray menu.".to_string(),
        };
        if let Err(e) = highlight_show(&[item], &style, style.default_duration) {
            tracing::warn!("the highlight test could not be shown: {e}");
        }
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

    let windows = Arc::new(Mutex::new(Windows::default()));
    let host: Arc<Mutex<dyn Host>> = Arc::new(Mutex::new(GuiHost {
        windows: Arc::clone(&windows),
    }));
    // The About window is there from the start, minimized, so it is in the dock.
    lock(&host).open(Window::About, true);
    let result = Arc::new(Mutex::new(None));
    let ui_loop = UiLoop {
        rx: Arc::clone(&rx),
        host: Arc::clone(&host),
        windows,
        result,
    };
    if let Some(ended) = run_on_main(ui_loop) {
        return ended;
    }
    // No window (unsupported session, or it ended): handle the messages here.
    loop {
        let msg = lock(&rx).recv();
        let Ok(msg) = msg else {
            return Err(GuiError("the tray thread is gone".to_string()));
        };
        if let Flow::Stop(result) = dispatch(msg, &mut *lock(&host)) {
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
