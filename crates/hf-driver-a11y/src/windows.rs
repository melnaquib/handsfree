//! Windows that accessibility cannot activate or close. On GNOME Wayland AT-SPI `GrabFocus` is
//! refused and closing a window is unsupported, because only the Shell may move the focus or close
//! another process's window. handsfree's GNOME Shell extension (`crates/handsfree/extension`)
//! exports `io.github.melnaquib.handsfree.Windows`; [`GnomeWindows`] calls it.
//!
//! A step tries the window manager first and falls back to accessibility when it is missing, fails
//! or finds no single window. Like the highlight interface, the extension trusts any process on the
//! session bus.

use std::fmt;
use std::sync::Mutex;
use std::time::Duration;

/// The bus name the extension owns (it is the highlight interface's).
pub const BUS_NAME: &str = "io.github.melnaquib.handsfree.Highlight";
/// The object path of the windows interface.
pub const OBJECT_PATH: &str = "/io/github/melnaquib/handsfree/Windows";
/// The windows interface: `ListWindows() -> s`, `Activate(u, s) -> (b, s)`, `Close(u, s) -> (b, s)`.
pub const INTERFACE: &str = "io.github.melnaquib.handsfree.Windows";
/// How long a call may take.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(2);

/// Why a window could not be activated or closed this way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowError(pub String);

impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WindowError {}

/// Brings a window to the front or closes it, by process id and title.
pub trait WindowManager: Send + Sync + fmt::Debug {
    /// Activates the one window of `pid` (any process if none) whose title is `title` (exactly, or
    /// failing that as a part; any title if empty). Gives the message the window manager answered.
    ///
    /// # Errors
    /// No such window, more than one, or the window manager is not there.
    fn activate(&self, pid: Option<u32>, title: &str) -> Result<String, WindowError>;

    /// Asks that window to close. The app may ask to save, so the window may stay.
    ///
    /// # Errors
    /// As [`WindowManager::activate`].
    fn close(&self, pid: Option<u32>, title: &str) -> Result<String, WindowError>;
}

/// The titles to try for a window, most specific first. AT-SPI and the window manager do not always
/// agree on a title (Chrome's AT-SPI name ends in " (Incognito)", the window manager's title does
/// not), so: the title as given, then without a trailing parenthesis, then none at all, which the
/// window manager accepts only when the process has just one window.
#[must_use]
pub fn title_candidates(title: &str) -> Vec<String> {
    let mut out = vec![title.to_string()];
    let trimmed = title
        .strip_suffix(')')
        .and_then(|t| t.rfind(" (").map(|i| t[..i].to_string()))
        .filter(|t| !t.is_empty());
    out.extend(trimmed);
    out.push(String::new());
    out.dedup();
    out
}

/// What a window manager does with a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowOp {
    Activate,
    Close,
}

/// Does `op` to the window of `pid` titled `title`, trying [`title_candidates`] in turn. Stops at
/// the first that works; gives the last error if none does.
///
/// # Errors
/// No candidate found exactly one window, or the window manager is not there.
pub fn do_window_op(
    wm: &dyn WindowManager,
    op: WindowOp,
    pid: Option<u32>,
    title: &str,
) -> Result<String, WindowError> {
    let mut last = WindowError("no window".into());
    for candidate in title_candidates(title) {
        // An empty title with no pid would match any window of any process: never ask that.
        if candidate.is_empty() && pid.is_none() {
            continue;
        }
        let done = match op {
            WindowOp::Activate => wm.activate(pid, &candidate),
            WindowOp::Close => wm.close(pid, &candidate),
        };
        match done {
            Ok(message) => return Ok(message),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// No window manager: every call fails, so a step uses accessibility.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoWindows;

impl WindowManager for NoWindows {
    fn activate(&self, _: Option<u32>, _: &str) -> Result<String, WindowError> {
        Err(WindowError("no window manager".into()))
    }

    fn close(&self, _: Option<u32>, _: &str) -> Result<String, WindowError> {
        Err(WindowError("no window manager".into()))
    }
}

/// The GNOME Shell extension, over D-Bus (`zbus`, blocking: call it from a blocking context).
#[derive(Debug, Default)]
pub struct GnomeWindows {
    connection: Mutex<Option<zbus::blocking::Connection>>,
}

impl GnomeWindows {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether this session says it is GNOME (`XDG_CURRENT_DESKTOP` has `GNOME` in it).
    #[must_use]
    pub fn session_is_gnome() -> bool {
        std::env::var("XDG_CURRENT_DESKTOP")
            .is_ok_and(|d| d.split(':').any(|part| part.eq_ignore_ascii_case("GNOME")))
    }

    fn connection(&self) -> Result<zbus::blocking::Connection, WindowError> {
        let mut slot = self
            .connection
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(conn) = &*slot {
            return Ok(conn.clone());
        }
        let conn = zbus::blocking::connection::Builder::session()
            .and_then(|b| b.method_timeout(CALL_TIMEOUT).build())
            .map_err(|e| WindowError(format!("no session bus: {e}")))?;
        *slot = Some(conn.clone());
        Ok(conn)
    }

    fn call(&self, method: &str, pid: Option<u32>, title: &str) -> Result<String, WindowError> {
        let conn = self.connection()?;
        let reply = conn
            .call_method(
                Some(BUS_NAME),
                OBJECT_PATH,
                Some(INTERFACE),
                method,
                &(pid.unwrap_or(0), title),
            )
            .map_err(|e| {
                // A dead connection is opened again next time; an error reply (no extension) is not.
                if !matches!(e, zbus::Error::MethodError(..)) {
                    *self
                        .connection
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                }
                WindowError(format!("the handsfree extension is not answering: {e}"))
            })?;
        let (ok, message): (bool, String) = reply
            .body()
            .deserialize()
            .map_err(|e| WindowError(format!("bad answer from the extension: {e}")))?;
        if ok {
            Ok(message)
        } else {
            Err(WindowError(message))
        }
    }
}

impl WindowManager for GnomeWindows {
    fn activate(&self, pid: Option<u32>, title: &str) -> Result<String, WindowError> {
        self.call("Activate", pid, title)
    }

    fn close(&self, pid: Option<u32>, title: &str) -> Result<String, WindowError> {
        self.call("Close", pid, title)
    }
}
