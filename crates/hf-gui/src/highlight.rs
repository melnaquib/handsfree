//! Whether the egui highlight overlay can work in this session. The overlay itself is in
//! `overlay.rs`.
//!
//! It works where a client may place a window at absolute coordinates and keep it on top: X11,
//! Windows and macOS. On Wayland (and XWayland, where the window would be placed wrongly and not
//! kept on top) it does not work, so it reports "unsupported" instead of drawing a window in the
//! wrong place.

use crate::app::GuiError;

/// Whether this session can show the overlay: `Ok` or the reason it cannot.
///
/// `linux` says whether the platform is Linux; `env` looks up an environment variable. Windows and
/// macOS are always fine. On Linux a Wayland session is refused (`XDG_SESSION_TYPE=wayland` or a
/// non-empty `WAYLAND_DISPLAY`, even when `DISPLAY` points to XWayland) and so is a session with no
/// display at all.
pub(crate) fn session_support(
    linux: bool,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(), String> {
    if !linux {
        return Ok(());
    }
    let set = |name: &str| env(name).is_some_and(|v| !v.is_empty());
    if env("XDG_SESSION_TYPE").is_some_and(|v| v.eq_ignore_ascii_case("wayland"))
        || set("WAYLAND_DISPLAY")
    {
        return Err(
            "the highlight overlay is not supported on Wayland: a window cannot be placed at \
             absolute coordinates or kept on top"
                .to_string(),
        );
    }
    if !set("DISPLAY") {
        return Err(
            "the highlight overlay needs a display: neither DISPLAY nor WAYLAND_DISPLAY is set"
                .to_string(),
        );
    }
    Ok(())
}

/// Whether the highlight overlay can be shown in this session. Opens no window.
///
/// # Errors
/// The session is Wayland (unsupported) or has no display; the message says which.
pub fn highlight_supported() -> Result<(), GuiError> {
    session_support(cfg!(target_os = "linux"), |name| std::env::var(name).ok()).map_err(GuiError)
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
mod tests;
