//! The highlight overlay client: one entry point, [`Overlay`], for an array of [`Item`]s (a
//! rectangle with an optional title and description) that two backends can draw.
//!
//! - **GNOME**: GNOME has no layer-shell, so a GNOME Shell extension (see `extension/extension.js`,
//!   installed by `handsfree doctor`) draws the items and exports [`INTERFACE`] on the session bus.
//!   [`ZbusHighlighter`] calls `SetStyle(ssiss)`, then `Show(a((iiii)ss))`, and later `Hide()`.
//!   Works on Wayland and X11 sessions, from any process.
//! - **egui** (feature `gui`): the tray app draws the items in one click-through window of its own
//!   (`hf_gui::highlight_show`). It works only inside the running tray process, on X11.
//!
//! [`Overlay`] is what callers hold: it picks the backend, applies the default duration from the
//! settings, and never fails the caller when the overlay is missing: it logs one warning per
//! episode and draws nothing. [`Overlay::try_show`] is the strict form that returns the error.
//!
//! The D-Bus calls are blocking (up to [`CALL_TIMEOUT`]); from async code call them through
//! `tokio::task::spawn_blocking`.

use hf_config::HighlightStyle;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The well-known bus name the extension owns.
pub const BUS_NAME: &str = "io.github.melnaquib.handsfree.Highlight";
/// The object path the extension exports.
pub const OBJECT_PATH: &str = "/io/github/melnaquib/handsfree/Highlight";
/// The D-Bus interface: `Show(a((iiii)ss))`, `SetStyle(ssiss)` and `Hide()`.
///
/// `Show` takes an array of `((x, y, w, h), title, descr)`, coordinates `int32` screen pixels, an
/// empty string meaning none. `SetStyle` takes the border colour, the fill colour (CSS `rgba(...)`),
/// the border thickness in pixels, the label text colour and the label background colour.
pub const INTERFACE: &str = "io.github.melnaquib.handsfree.Highlight";
/// How long a D-Bus call may take before it fails (NFR-004).
pub const CALL_TIMEOUT: Duration = Duration::from_secs(2);
/// Most items one call may show.
pub const MAX_ITEMS: usize = 100;
/// Longest title, in characters; more is cut with an ellipsis.
pub const MAX_TITLE_CHARS: usize = 200;
/// Longest description, in characters; more is cut with an ellipsis.
pub const MAX_DESCR_CHARS: usize = 500;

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
    /// The list of items is empty; use `hide` to clear the screen.
    #[error("there is nothing to highlight: the list of items is empty")]
    NoItems,
    /// More than [`MAX_ITEMS`] items.
    #[error("too many items to highlight: {count} (at most {MAX_ITEMS})")]
    TooManyItems {
        /// How many were given.
        count: usize,
    },
    /// The overlay cannot be reached: no extension, not GNOME, no session bus, or the tray's
    /// overlay is not running in this process.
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

/// One thing to highlight: a rectangle with an optional title and description. `None` and an empty
/// string are the same (none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The rectangle.
    pub rect: Rect,
    /// A short name for what is highlighted.
    pub title: Option<String>,
    /// A longer explanation.
    pub descr: Option<String>,
}

impl Item {
    /// An item without a title or description.
    #[must_use]
    pub fn new(rect: Rect) -> Self {
        Self {
            rect,
            title: None,
            descr: None,
        }
    }

    /// The same item with a title.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The same item with a description.
    #[must_use]
    pub fn with_descr(mut self, descr: impl Into<String>) -> Self {
        self.descr = Some(descr.into());
        self
    }
}

/// One item as D-Bus sends it: `((x, y, w, h), title, descr)`, signature `((iiii)ss)`.
pub type WireItem = ((i32, i32, i32, i32), String, String);

/// Refuse a list that cannot be shown: empty or longer than [`MAX_ITEMS`].
///
/// # Errors
/// [`HighlightError::NoItems`] or [`HighlightError::TooManyItems`].
pub fn check_items(items: &[Item]) -> Result<(), HighlightError> {
    match items.len() {
        0 => Err(HighlightError::NoItems),
        n if n > MAX_ITEMS => Err(HighlightError::TooManyItems { count: n }),
        _ => Ok(()),
    }
}

/// `text` cut to `max` characters (the last one an ellipsis when it was cut), with control
/// characters replaced by a space: the text is drawn, never interpreted.
#[must_use]
pub fn clamp_text(text: &str, max: usize) -> String {
    let clean: Vec<char> = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if clean.len() <= max {
        return clean.into_iter().collect();
    }
    let mut cut: String = clean[..max.saturating_sub(1)].iter().collect();
    cut.push('…');
    cut
}

/// The items as D-Bus sends them: text cut to its limits, `None` as the empty string.
#[must_use]
pub fn to_wire(items: &[Item]) -> Vec<WireItem> {
    items
        .iter()
        .map(|item| {
            let r = item.rect;
            (
                (r.x, r.y, r.w, r.h),
                clamp_text(item.title.as_deref().unwrap_or(""), MAX_TITLE_CHARS),
                clamp_text(item.descr.as_deref().unwrap_or(""), MAX_DESCR_CHARS),
            )
        })
        .collect()
}

/// A colour as the CSS text the extension puts in a style: `rgba(255, 106, 19, 0.188)`.
#[must_use]
pub fn css_rgba(rgba: [u8; 4]) -> String {
    let alpha = f64::from(rgba[3]) / 255.0;
    format!("rgba({}, {}, {}, {alpha:.3})", rgba[0], rgba[1], rgba[2])
}

/// Something that can show and hide highlighted items.
pub trait Highlighter: Send + Sync {
    /// Show `items` above all windows for `duration`, replacing what is shown. The backend hides
    /// them again after `duration` unless a newer call or [`Highlighter::hide`] came first.
    ///
    /// # Errors
    /// [`HighlightError::Unavailable`] when the overlay cannot be reached.
    fn show(
        &self,
        items: &[Item],
        style: &HighlightStyle,
        duration: Duration,
    ) -> Result<(), HighlightError>;

    /// Hide everything. Succeeds when nothing is shown.
    ///
    /// # Errors
    /// [`HighlightError::Unavailable`] when the overlay cannot be reached.
    fn hide(&self) -> Result<(), HighlightError>;
}

/// Runs a program. A seam so tests record the command instead of running it (`handsfree doctor`
/// uses it to run `gnome-extensions`).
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

/// State shared with the timer threads of a [`ZbusHighlighter`].
struct ZbusInner {
    /// The session connection, opened on first use and dropped when a call shows it is broken.
    connection: Mutex<Option<zbus::blocking::Connection>>,
    /// The bus name to call; `None` on a peer-to-peer connection (tests).
    destination: Option<String>,
    /// Counts calls; a timer hides only when no newer call came.
    generation: AtomicU64,
}

/// Calls the GNOME extension over D-Bus with `zbus`.
#[derive(Clone)]
pub struct ZbusHighlighter {
    inner: Arc<ZbusInner>,
}

impl Default for ZbusHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl ZbusHighlighter {
    /// A client for the session bus. The connection is opened on the first call.
    #[must_use]
    pub fn new() -> Self {
        Self::build(None, Some(BUS_NAME.to_string()))
    }

    /// A client over an existing `connection`, calling `destination` (`None` for a peer-to-peer
    /// connection). The tests use it with a private bus.
    #[must_use]
    pub fn with_connection(
        connection: zbus::blocking::Connection,
        destination: Option<String>,
    ) -> Self {
        Self::build(Some(connection), destination)
    }

    fn build(connection: Option<zbus::blocking::Connection>, destination: Option<String>) -> Self {
        Self {
            inner: Arc::new(ZbusInner {
                connection: Mutex::new(connection),
                destination,
                generation: AtomicU64::new(0),
            }),
        }
    }
}

/// A D-Bus failure as the error callers see.
fn unavailable(err: &zbus::Error) -> HighlightError {
    HighlightError::Unavailable(err.to_string())
}

impl ZbusInner {
    /// The connection, opened when there is none.
    fn connection(&self) -> Result<zbus::blocking::Connection, zbus::Error> {
        let mut slot = self
            .connection
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(conn) = &*slot {
            return Ok(conn.clone());
        }
        let conn = zbus::blocking::connection::Builder::session()?
            .method_timeout(CALL_TIMEOUT)
            .build()?;
        *slot = Some(conn.clone());
        Ok(conn)
    }

    /// Make one call on the extension's interface. `send` performs it on the connection, given the
    /// destination.
    fn call(
        &self,
        send: impl FnOnce(&zbus::blocking::Connection, Option<&str>) -> zbus::Result<zbus::Message>,
    ) -> Result<(), HighlightError> {
        let conn = self.connection().map_err(|e| unavailable(&e))?;
        match send(&conn, self.destination.as_deref()) {
            Ok(_) => Ok(()),
            Err(err) => {
                // An error reply (a name nobody owns, a missing extension) leaves the connection
                // fine; anything else may mean it is dead, so the next call opens a new one.
                if !matches!(err, zbus::Error::MethodError(..)) {
                    *self
                        .connection
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                }
                Err(unavailable(&err))
            }
        }
    }

    fn set_style(&self, style: &HighlightStyle) -> Result<(), HighlightError> {
        let body = (
            css_rgba(style.border),
            css_rgba(style.fill),
            i32::try_from(style.thickness).unwrap_or(i32::MAX),
            css_rgba(style.label_text),
            css_rgba(style.label_background),
        );
        self.call(|conn, to| conn.call_method(to, OBJECT_PATH, Some(INTERFACE), "SetStyle", &body))
    }

    fn show(&self, items: &[Item]) -> Result<(), HighlightError> {
        let body = (to_wire(items),);
        self.call(|conn, to| conn.call_method(to, OBJECT_PATH, Some(INTERFACE), "Show", &body))
    }

    fn hide(&self) -> Result<(), HighlightError> {
        self.call(|conn, to| conn.call_method(to, OBJECT_PATH, Some(INTERFACE), "Hide", &()))
    }
}

impl Highlighter for ZbusHighlighter {
    fn show(
        &self,
        items: &[Item],
        style: &HighlightStyle,
        duration: Duration,
    ) -> Result<(), HighlightError> {
        let inner = &self.inner;
        // A newer call makes every older timer harmless.
        let generation = inner.generation.fetch_add(1, Ordering::SeqCst) + 1;
        inner.set_style(style)?;
        inner.show(items)?;
        let timer = Arc::clone(inner);
        std::thread::Builder::new()
            .name("handsfree-highlight-timer".to_string())
            .spawn(move || {
                std::thread::sleep(duration);
                if timer.generation.load(Ordering::SeqCst) == generation {
                    if let Err(err) = timer.hide() {
                        tracing::debug!("the highlight could not be hidden: {err}");
                    }
                }
            })
            .map(|_| ())
            .map_err(|e| {
                HighlightError::Unavailable(format!("the hide timer could not start: {e}"))
            })
    }

    fn hide(&self) -> Result<(), HighlightError> {
        self.inner.generation.fetch_add(1, Ordering::SeqCst);
        self.inner.hide()
    }
}

/// Draws the items in the tray app's egui overlay (only inside the tray process).
#[cfg(feature = "gui")]
#[derive(Debug, Default, Clone, Copy)]
pub struct EguiHighlighter;

#[cfg(feature = "gui")]
impl Highlighter for EguiHighlighter {
    fn show(
        &self,
        items: &[Item],
        style: &HighlightStyle,
        duration: Duration,
    ) -> Result<(), HighlightError> {
        let items: Vec<hf_gui::OverlayItem> = items
            .iter()
            .map(|item| hf_gui::OverlayItem {
                x: item.rect.x,
                y: item.rect.y,
                w: item.rect.w,
                h: item.rect.h,
                title: item.title.clone().unwrap_or_default(),
                descr: item.descr.clone().unwrap_or_default(),
            })
            .collect();
        hf_gui::highlight_show(&items, style, duration)
            .map_err(|e| HighlightError::Unavailable(e.to_string()))
    }

    fn hide(&self) -> Result<(), HighlightError> {
        hf_gui::highlight_hide().map_err(|e| HighlightError::Unavailable(e.to_string()))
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
    fn show(&self, _: &[Item], _: &HighlightStyle, _: Duration) -> Result<(), HighlightError> {
        Err(HighlightError::Unavailable(self.reason.clone()))
    }

    fn hide(&self) -> Result<(), HighlightError> {
        Err(HighlightError::Unavailable(self.reason.clone()))
    }
}

/// Which backend a desktop gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// The GNOME Shell extension over D-Bus.
    Gnome,
    /// The egui overlay of the tray app.
    Egui,
    /// None; the text says why.
    None(String),
}

/// The backend for a desktop: GNOME (`XDG_CURRENT_DESKTOP` contains `GNOME`) uses the extension,
/// whatever the session type; otherwise the egui overlay when `egui` says the session supports it,
/// otherwise none. `egui` is `Ok` or the reason it cannot be used (`None` when this build has no
/// GUI).
#[must_use]
pub fn choose_backend(current_desktop: Option<&str>, egui: Option<Result<(), String>>) -> Backend {
    if current_desktop.is_some_and(|d| d.to_ascii_uppercase().contains("GNOME")) {
        return Backend::Gnome;
    }
    match egui {
        Some(Ok(())) => Backend::Egui,
        Some(Err(why)) => Backend::None(why),
        None => Backend::None(
            "the highlight overlay is available on GNOME, or in the tray app of a GUI build"
                .to_string(),
        ),
    }
}

/// What callers hold. A missing overlay never fails the caller: [`Overlay::show`] and
/// [`Overlay::hide`] log one warning per episode (until a call succeeds again) and return `Ok`.
pub struct Overlay {
    inner: Box<dyn Highlighter>,
    style: HighlightStyle,
    hint: &'static str,
    in_episode: AtomicBool,
    warnings: AtomicUsize,
}

impl Overlay {
    /// Wrap a highlighter; `style` comes from the settings (`Settings::highlight.style()`).
    #[must_use]
    pub fn new(inner: Box<dyn Highlighter>, style: HighlightStyle) -> Self {
        Self {
            inner,
            style,
            hint: "",
            in_episode: AtomicBool::new(false),
            warnings: AtomicUsize::new(0),
        }
    }

    /// The overlay for this desktop (see [`choose_backend`]).
    #[must_use]
    pub fn detect(current_desktop: Option<&str>, style: HighlightStyle) -> Self {
        #[cfg(feature = "gui")]
        let egui = Some(hf_gui::highlight_supported().map_err(|e| e.to_string()));
        #[cfg(not(feature = "gui"))]
        let egui = None;
        let (inner, hint): (Box<dyn Highlighter>, &'static str) =
            match choose_backend(current_desktop, egui) {
                Backend::Gnome => (
                    Box::new(ZbusHighlighter::new()),
                    "On GNOME run `handsfree doctor` to install the extension, then log out and in on Wayland",
                ),
                #[cfg(feature = "gui")]
                Backend::Egui => (
                    Box::new(EguiHighlighter),
                    "The egui overlay runs inside the handsfree tray app",
                ),
                #[cfg(not(feature = "gui"))]
                Backend::Egui => (Box::new(NoHighlight::new("this build has no GUI")), ""),
                Backend::None(why) => (Box::new(NoHighlight::new(why)), ""),
            };
        let mut overlay = Self::new(inner, style);
        overlay.hint = hint;
        overlay
    }

    /// The style items are drawn with.
    #[must_use]
    pub fn style(&self) -> &HighlightStyle {
        &self.style
    }

    /// Show `items` for `duration`, or for the default duration from the settings when `None`.
    /// A missing overlay is returned as an error and not logged; see [`Overlay::show`].
    ///
    /// # Errors
    /// [`HighlightError::NoItems`] or [`HighlightError::TooManyItems`] (nothing is sent), or
    /// [`HighlightError::Unavailable`].
    pub fn try_show(
        &self,
        items: &[Item],
        duration: Option<Duration>,
    ) -> Result<(), HighlightError> {
        check_items(items)?;
        let duration = duration.unwrap_or(self.style.default_duration);
        self.inner.show(items, &self.style, duration)
    }

    /// Show `items` for `duration` (the default from the settings when `None`), replacing what is
    /// shown. A missing overlay is logged, not returned.
    ///
    /// # Errors
    /// [`HighlightError::NoItems`] or [`HighlightError::TooManyItems`]. Nothing is sent then.
    pub fn show(&self, items: &[Item], duration: Option<Duration>) -> Result<(), HighlightError> {
        check_items(items)?;
        let result = self.try_show(items, duration);
        self.settle(result);
        Ok(())
    }

    /// Hide everything. A missing overlay is logged, not returned.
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
                    tracing::warn!("{err}; no highlight is drawn. {}", self.hint);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
pub(crate) mod tests;
