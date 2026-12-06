//! The highlight overlay: a transparent, click-through, always-on-top rectangle border at given
//! screen coordinates, shown by an egui window of its own.
//!
//! It works where a client may place a window at absolute coordinates and keep it on top: X11,
//! Windows and macOS. On Wayland it does not work (no absolute position, no always-on-top), so it
//! reports "unsupported" instead of drawing a window in the wrong place.
//!
//! The overlay is the root window of a short-lived process (`handsfree highlight`), like Settings
//! and About, so no hidden root window is needed. It takes no input and sends none.

use crate::app::GuiError;
use eframe::egui;
use std::time::{Duration, Instant};

/// Thickness of the border in points.
const STROKE_WIDTH: f32 = 4.0;

/// Border colour: orange-red, readable on light and dark backgrounds.
const STROKE_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 64, 32);

/// Whether this session can show the overlay: `Ok` or the reason it cannot.
///
/// `linux` says whether the platform is Linux; `env` looks up an environment variable. Windows and
/// macOS are always fine. On Linux a Wayland session is refused (`XDG_SESSION_TYPE=wayland` or a
/// non-empty `WAYLAND_DISPLAY`, even when `DISPLAY` points to XWayland, where a window would be
/// placed wrongly and not kept on top) and so is a session with no display at all.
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

/// Refuse a rectangle or duration that cannot be shown.
///
/// Positions may be negative (a monitor left of or above the primary) but must be finite; the size
/// and the duration must be finite and greater than zero.
pub(crate) fn check(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    duration: Duration,
) -> Result<(), String> {
    if !x.is_finite() || !y.is_finite() {
        return Err("the highlight position must be finite numbers".to_string());
    }
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err("the highlight width and height must be greater than zero".to_string());
    }
    if duration.is_zero() {
        return Err("the highlight duration must be greater than zero".to_string());
    }
    Ok(())
}

/// The window settings for a rectangle at (`x`, `y`) in screen points, `width` by `height`:
/// no decorations, transparent, always on top, clicks pass through, not in the taskbar, not
/// resizable, never the active window.
pub(crate) fn viewport_builder(x: f32, y: f32, width: f32, height: f32) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title("handsfree highlight")
        .with_position([x, y])
        .with_inner_size([width, height])
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_mouse_passthrough(true)
        .with_taskbar(false)
        .with_resizable(false)
        .with_active(false)
}

/// The rectangle the border is drawn on: the window's own rectangle, shrunk so the whole stroke
/// stays inside the window.
pub(crate) fn border_rect(window: egui::Rect) -> egui::Rect {
    window.shrink(STROKE_WIDTH / 2.0)
}

/// Draws the border and ends the window at the deadline.
struct HighlightApp {
    deadline: Instant,
}

impl eframe::App for HighlightApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        if now >= self.deadline {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        ui.ctx().request_repaint_after(self.deadline - now);
        ui.painter().rect_stroke(
            border_rect(ui.max_rect()),
            0.0,
            egui::Stroke::new(STROKE_WIDTH, STROKE_COLOR),
            egui::StrokeKind::Middle,
        );
    }
}

/// Show a rectangle border for `duration` at (`x`, `y`) in screen points (logical, as egui uses
/// them; the caller converts for a scaled display), `width` by `height`, above all other windows,
/// letting clicks through. Blocks until the window closes.
///
/// Call it from the main thread of a process of its own (`handsfree highlight`): winit needs the
/// main thread on macOS and Windows.
///
/// # Errors
/// The session is Wayland or has no display ([`highlight_supported`]), the rectangle or duration
/// is not valid, or the window could not be created. No window is made in the first two cases.
pub fn highlight_window(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    duration: Duration,
) -> Result<(), GuiError> {
    highlight_supported()?;
    check(x, y, width, height, duration).map_err(GuiError)?;
    let options = eframe::NativeOptions {
        viewport: viewport_builder(x, y, width, height),
        ..Default::default()
    };
    let deadline = Instant::now() + duration;
    tracing::debug!(
        x,
        y,
        width,
        height,
        ?duration,
        "showing the highlight overlay"
    );
    eframe::run_native(
        "handsfree highlight",
        options,
        Box::new(move |_| Ok(Box::new(HighlightApp { deadline }))),
    )
    .map_err(|e| GuiError(e.to_string()))
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
mod tests;
