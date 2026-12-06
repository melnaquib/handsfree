//! The GUI's threads (Linux). egui/eframe runs on the main thread, as winit wants; GTK (the tray) runs
//! on a thread of its own, the pattern of the `tray-icon` egui example. The tray never touches
//! egui: its menu entries send a [`UiMsg`] over a channel and wake the egui window, whose frame
//! handles the message on the main thread.
//!
//! - Quit ends the loop, [`run`] returns and handsfree stops.
//! - Status, Settings and About open as egui viewports of the same loop (see `windows.rs`): no child
//!   process and no second winit event loop. A second click focuses the open window; closing a
//!   window ends only that window. The root window of the loop is the hidden overlay window where
//!   the overlay works (X11) and, where it does not (Wayland), a real, visible "handsfree status"
//!   window showing the run log (an experiment: a transparent 1x1 root was rejected by a GNOME 50
//!   compositor; see ADR 0008). Wayland lets a client minimize itself but not restore itself, so
//!   nothing is minimized there. Closing the status window ends the egui loop, which triggers the
//!   fallback below; until then Status focuses it, best effort.
//! - Fallback: if there is no display for egui, `HANDSFREE_GUI_WINDOWS=processes` is set, or the
//!   egui window fails or ends, Settings and About open as separate processes (`handsfree settings`,
//!   `handsfree about`) by [`ProcessHost`]; Status has no process form (it shows this process's
//!   live log), so it logs why and does nothing there. [`choose_host`] makes the first choice.
//! - "Highlight test" calls the callback the host installed with [`set_highlight_test`] (handsfree
//!   supplies one that goes through its platform-aware `Overlay`: the GNOME extension on GNOME, the
//!   egui overlay elsewhere). hf-gui cannot depend on handsfree, and drawing with egui directly
//!   always failed on Wayland. A failing or panicking callback is a warning, never a stop.
//! - If the tray thread fails to start or panics, a message says so; [`run`] returns the error,
//!   which the caller logs, instead of leaving a dead tray behind.
//! - Every failure to open a window or start a process is logged as a warning with its reason, and
//!   the tray keeps running.
//!
//! On other platforms the tray is a stub (see `lib.rs`). The message handling and the host choice are
//! covered by tests with fakes and the window state by tests with a headless harness; the threads,
//! GTK and the real windows and processes are not (they need a desktop).

use crate::app::GuiError;
use crate::highlight::highlight_supported;
use crate::overlay::{run_on_main, wake_ui, UiLoop};
use crate::windows::{Opened, Window, Windows};
use std::process::{Child, Command, Stdio};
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

/// Which way Settings, About and Status are opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostKind {
    /// As viewports of the egui loop, whose root window is the hidden overlay window (X11) or the
    /// visible status window (Wayland).
    Viewports,
    /// As separate `handsfree settings` / `handsfree about` processes (no display for egui, forced
    /// by `HANDSFREE_GUI_WINDOWS=processes`, or the egui window failed).
    Processes,
}

/// The environment variable that forces the separate-process windows (`processes`), in case the
/// compositor accepts the root window but never draws the viewports.
pub(crate) const WINDOWS_ENV: &str = "HANDSFREE_GUI_WINDOWS";

/// The host for a session: viewports whenever there is a display for the egui window, unless
/// `forced_processes`.
pub(crate) fn choose_host(display: bool, forced_processes: bool) -> HostKind {
    if display && !forced_processes {
        HostKind::Viewports
    } else {
        HostKind::Processes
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

/// A started window process.
pub(crate) trait Running {
    /// Whether it has not exited yet.
    fn is_running(&mut self) -> bool;
}

impl Running for Child {
    fn is_running(&mut self) -> bool {
        matches!(self.try_wait(), Ok(None))
    }
}

/// Starts `handsfree <args>`; a seam so tests start nothing.
pub(crate) trait Spawn: Send {
    /// Start the process.
    ///
    /// # Errors
    /// The executable could not be found or started.
    fn spawn(&mut self, args: &[&str]) -> std::io::Result<Box<dyn Running + Send>>;
}

/// Starts this executable again with the window's arguments.
pub(crate) struct SelfSpawn;

impl Spawn for SelfSpawn {
    fn spawn(&mut self, args: &[&str]) -> std::io::Result<Box<dyn Running + Send>> {
        let child = std::env::current_exe().and_then(|exe| {
            Command::new(exe)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
        })?;
        Ok(Box::new(child))
    }
}

/// Opens Settings and About as separate processes, one of each at a time (the process cannot be
/// focused, so a second request while it runs does nothing). A failure is a warning, never silent.
pub(crate) struct ProcessHost<S: Spawn = SelfSpawn> {
    spawner: S,
    settings: Option<Box<dyn Running + Send>>,
    about: Option<Box<dyn Running + Send>>,
}

impl<S: Spawn> ProcessHost<S> {
    pub(crate) fn new(spawner: S) -> Self {
        Self {
            spawner,
            settings: None,
            about: None,
        }
    }
}

impl<S: Spawn> Host for ProcessHost<S> {
    fn open(&mut self, window: Window, minimized: bool) -> Opened {
        if window == Window::Status {
            // The status window shows this process's live log, which another process cannot read,
            // so there is no cheap process form of it.
            tracing::warn!(
                "the status window needs the egui window of this process; it is not available while Settings and About open as separate processes"
            );
            return Opened::Failed;
        }
        let (slot, args): (_, &[&str]) = match (window, minimized) {
            (Window::Status, _) => return Opened::Failed,
            (Window::Settings, _) => (&mut self.settings, &["settings"]),
            (Window::About, false) => (&mut self.about, &["about"]),
            (Window::About, true) => (&mut self.about, &["about", "minimized"]),
        };
        if slot.as_mut().is_some_and(|p| p.is_running()) {
            return Opened::Focused;
        }
        match self.spawner.spawn(args) {
            Ok(process) => {
                *slot = Some(process);
                Opened::New
            }
            Err(e) => {
                tracing::warn!(
                    "the {window:?} window could not start (handsfree {}): {e}",
                    args.join(" ")
                );
                Opened::Failed
            }
        }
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

    let forced = std::env::var(WINDOWS_ENV).is_ok_and(|v| v.eq_ignore_ascii_case("processes"));
    if choose_host(has_display(), forced) == HostKind::Viewports {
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
        tracing::warn!("the egui window ended; Settings and About now open as separate processes");
    } else {
        tracing::info!("no egui window ({WINDOWS_ENV} or no display); Settings and About open as separate processes");
    }
    // No egui window (unsupported session, or it failed): handle the messages here, opening the
    // windows as processes.
    let mut host = ProcessHost::new(SelfSpawn);
    // Not on Wayland: a minimized window cannot be restored there.
    if highlight_supported().is_ok() {
        host.open(Window::About, true);
    }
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
