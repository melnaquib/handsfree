//! The highlight overlay client. GNOME has no layer-shell, so a GNOME Shell extension (see
//! `extension/extension.js`, installed by `handsfree doctor`) draws the rectangle and exports
//! [`INTERFACE`] on the session bus. This module calls it.
//!
//! The calls go through the `gdbus` tool from GLib (present on every GNOME desktop) because the
//! D-Bus crate `zbus` is not an approved dependency yet. A `zbus` client replaces
//! [`GdbusHighlighter`] behind the [`Highlighter`] trait without touching callers.
//!
//! [`Overlay`] is what callers hold: a missing extension never fails a run, it logs one warning per
//! episode and draws nothing.

use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// The well-known bus name the extension owns.
pub const BUS_NAME: &str = "io.github.melnaquib.handsfree.Highlight";
/// The object path the extension exports.
pub const OBJECT_PATH: &str = "/io/github/melnaquib/handsfree/Highlight";
/// The D-Bus interface: `Show(x, y, w, h)` and `Hide()`, all coordinates `int32` screen pixels.
pub const INTERFACE: &str = "io.github.melnaquib.handsfree.Highlight";
/// Seconds `gdbus` waits for a reply (NFR-001).
const CALL_TIMEOUT_SECS: u32 = 2;

/// Why a highlight call failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HighlightError {
    /// The rectangle has no area.
    #[error("highlight rectangle must have a positive width and height, got {w}x{h}")]
    EmptyRect {
        /// Width given.
        w: i32,
        /// Height given.
        h: i32,
    },
    /// The overlay cannot be reached: no extension, no `gdbus`, not GNOME or no session bus.
    #[error("highlight overlay unavailable: {0}")]
    Unavailable(String),
}

/// A screen rectangle in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width, at least 1.
    pub w: i32,
    /// Height, at least 1.
    pub h: i32,
}

impl Rect {
    /// A rectangle with a positive width and height.
    ///
    /// # Errors
    /// [`HighlightError::EmptyRect`] when `w` or `h` is zero or negative.
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Result<Self, HighlightError> {
        if w <= 0 || h <= 0 {
            return Err(HighlightError::EmptyRect { w, h });
        }
        Ok(Self { x, y, w, h })
    }
}

/// Something that can show and hide the highlight.
pub trait Highlighter: Send + Sync {
    /// Show the rectangle above all windows.
    ///
    /// # Errors
    /// [`HighlightError::Unavailable`] when the overlay cannot be reached.
    fn show(&self, rect: Rect) -> Result<(), HighlightError>;

    /// Hide the rectangle. Succeeds when nothing is shown.
    ///
    /// # Errors
    /// [`HighlightError::Unavailable`] when the overlay cannot be reached.
    fn hide(&self) -> Result<(), HighlightError>;
}

/// Runs a program. A seam so tests record the command instead of running it.
pub trait CommandRunner: Send + Sync {
    /// Run `program` with `args`; `Err` carries the failure text.
    ///
    /// # Errors
    /// The program is missing or exited with a failure status.
    fn run(&self, program: &str, args: &[String]) -> Result<(), String>;
}

/// Runs programs with [`std::process::Command`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn run(&self, program: &str, args: &[String]) -> Result<(), String> {
        let out = Command::new(program)
            .args(args)
            .output()
            .map_err(|e| format!("cannot run {program}: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let text = String::from_utf8_lossy(&out.stderr);
        let text = text.trim();
        Err(if text.is_empty() {
            format!("{program} failed with {}", out.status)
        } else {
            text.to_string()
        })
    }
}

/// Calls the extension through `gdbus call --session`.
#[derive(Debug, Default, Clone, Copy)]
pub struct GdbusHighlighter<R = SystemRunner> {
    runner: R,
}

impl<R: CommandRunner> GdbusHighlighter<R> {
    /// A client that runs `gdbus` through `runner`.
    #[must_use]
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    /// The `gdbus` arguments for one method call. Integers are written as GVariant text
    /// (`int32 -5`) so a negative number is never read as an option.
    #[must_use]
    pub fn call_args(method: &str, ints: &[i32]) -> Vec<String> {
        let mut args: Vec<String> = [
            "call",
            "--session",
            "--timeout",
            &CALL_TIMEOUT_SECS.to_string(),
            "--dest",
            BUS_NAME,
            "--object-path",
            OBJECT_PATH,
            "--method",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        args.push(format!("{INTERFACE}.{method}"));
        args.extend(ints.iter().map(|n| format!("int32 {n}")));
        args
    }

    fn call(&self, method: &str, ints: &[i32]) -> Result<(), HighlightError> {
        self.runner
            .run("gdbus", &Self::call_args(method, ints))
            .map_err(HighlightError::Unavailable)
    }
}

impl<R: CommandRunner> Highlighter for GdbusHighlighter<R> {
    fn show(&self, rect: Rect) -> Result<(), HighlightError> {
        self.call("Show", &[rect.x, rect.y, rect.w, rect.h])
    }

    fn hide(&self) -> Result<(), HighlightError> {
        self.call("Hide", &[])
    }
}

/// The overlay of a desktop that has none: every call is unavailable.
#[derive(Debug, Clone)]
pub struct NoHighlight {
    reason: String,
}

impl NoHighlight {
    /// An overlay that is unavailable for `reason`.
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl Highlighter for NoHighlight {
    fn show(&self, _: Rect) -> Result<(), HighlightError> {
        Err(HighlightError::Unavailable(self.reason.clone()))
    }

    fn hide(&self) -> Result<(), HighlightError> {
        Err(HighlightError::Unavailable(self.reason.clone()))
    }
}

/// What callers hold. A missing overlay never fails the caller: [`Overlay::show`] and
/// [`Overlay::hide`] log one warning per episode (until a call succeeds again) and return `Ok`.
pub struct Overlay {
    inner: Box<dyn Highlighter>,
    in_episode: AtomicBool,
    warnings: AtomicUsize,
}

impl Overlay {
    /// Wrap a highlighter.
    #[must_use]
    pub fn new(inner: Box<dyn Highlighter>) -> Self {
        Self {
            inner,
            in_episode: AtomicBool::new(false),
            warnings: AtomicUsize::new(0),
        }
    }

    /// The overlay for this desktop: `gdbus` calls on GNOME (`XDG_CURRENT_DESKTOP` contains
    /// `GNOME`), otherwise an overlay that is unavailable.
    #[must_use]
    pub fn detect(current_desktop: Option<&str>) -> Self {
        let gnome = current_desktop.is_some_and(|d| d.to_ascii_uppercase().contains("GNOME"));
        if gnome {
            Self::new(Box::new(GdbusHighlighter::new(SystemRunner)))
        } else {
            Self::new(Box::new(NoHighlight::new(
                "the highlight overlay is only available on GNOME",
            )))
        }
    }

    /// Show the rectangle. A missing overlay is logged, not returned.
    ///
    /// # Errors
    /// [`HighlightError::EmptyRect`] when `w` or `h` is not positive. Nothing is sent then.
    pub fn show(&self, x: i32, y: i32, w: i32, h: i32) -> Result<(), HighlightError> {
        let rect = Rect::new(x, y, w, h)?;
        let result = self.inner.show(rect);
        self.settle(result);
        Ok(())
    }

    /// Hide the rectangle. A missing overlay is logged, not returned.
    ///
    /// # Errors
    /// None today; the signature matches [`Overlay::show`].
    pub fn hide(&self) -> Result<(), HighlightError> {
        let result = self.inner.hide();
        self.settle(result);
        Ok(())
    }

    /// How many warnings this overlay has logged (one per episode).
    #[must_use]
    pub fn warnings(&self) -> usize {
        self.warnings.load(Ordering::Relaxed)
    }

    fn settle(&self, result: Result<(), HighlightError>) {
        match result {
            Ok(()) => self.in_episode.store(false, Ordering::Relaxed),
            Err(err) => {
                if !self.in_episode.swap(true, Ordering::Relaxed) {
                    self.warnings.fetch_add(1, Ordering::Relaxed);
                    tracing::warn!(
                        "{err}; no highlight is drawn. On GNOME run `handsfree doctor` to install the extension, then log out and in on Wayland"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
pub(crate) mod tests;
