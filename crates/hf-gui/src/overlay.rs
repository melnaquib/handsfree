//! The highlight overlay inside the running tray app: one transparent, click-through,
//! always-on-top window that draws every highlighted item (rectangle, optional title and
//! description) and is hidden when there is nothing to show.
//!
//! The window is created once, when the tray starts, on a thread of its own (the tray's GTK loop
//! owns the main thread). A winit event loop cannot be created twice in a process, so the window is
//! never destroyed: it is hidden when idle and moved and resized for each call. It works where a
//! client may place a window at absolute coordinates and keep it on top (X11); on Wayland and
//! XWayland it reports "unsupported" instead of drawing in the wrong place. It takes no input and
//! sends none.
//!
//! Callers use [`highlight_show`] and [`highlight_hide`]; both fail with a [`GuiError`] when the
//! overlay is not running (no tray, unsupported session, or the window ended).

use crate::app::GuiError;
use crate::highlight::highlight_supported;
use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect};
use hf_config::HighlightStyle;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Most items one call may show.
pub const MAX_ITEMS: usize = 100;
/// Longest title, in characters; more is cut with an ellipsis.
pub const MAX_TITLE_CHARS: usize = 200;
/// Longest description, in characters; more is cut with an ellipsis.
pub const MAX_DESCR_CHARS: usize = 500;

/// Space kept around the drawing inside the window, in points.
const PAD: f32 = 2.0;
/// Room above an item for its label, in points (four lines of text and padding).
const LABEL_ROOM: f32 = 96.0;
/// Narrowest and widest a label may be, in points.
const LABEL_MIN_WIDTH: f32 = 200.0;
const LABEL_MAX_WIDTH: f32 = 360.0;
/// Space around the text inside a label, in points.
const LABEL_PADDING: f32 = 5.0;
/// Most lines of text in a label.
const LABEL_MAX_ROWS: usize = 4;
/// How often an idle (hidden) window wakes, so its event loop stays alive and notices a new scene.
const IDLE_WAKE: Duration = Duration::from_millis(250);

/// One thing to highlight: a rectangle in screen points with an optional title and description.
/// An empty string means none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayItem {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width, at least 1.
    pub w: i32,
    /// Height, at least 1.
    pub h: i32,
    /// Title, or empty.
    pub title: String,
    /// Description, or empty.
    pub descr: String,
}

impl OverlayItem {
    /// The rectangle in screen points.
    fn rect(&self) -> Rect {
        #[allow(clippy::cast_precision_loss)]
        Rect::from_min_size(
            pos2(self.x as f32, self.y as f32),
            vec2(self.w as f32, self.h as f32),
        )
    }

    fn has_label(&self) -> bool {
        !self.title.is_empty() || !self.descr.is_empty()
    }
}

/// Refuse a list of items that cannot be shown: none, too many, or a rectangle with no area.
pub(crate) fn validate_items(items: &[OverlayItem]) -> Result<(), String> {
    if items.is_empty() {
        return Err("there is nothing to highlight: the list of items is empty".to_string());
    }
    if items.len() > MAX_ITEMS {
        return Err(format!(
            "too many items to highlight: {} (at most {MAX_ITEMS})",
            items.len()
        ));
    }
    if let Some(i) = items.iter().position(|i| i.w <= 0 || i.h <= 0) {
        return Err(format!(
            "highlight item {i} has no area: width and height must be greater than zero"
        ));
    }
    Ok(())
}

/// `text` cut to `max` characters (the last one an ellipsis when it was cut), with control
/// characters replaced by a space: the text is drawn, never interpreted.
pub(crate) fn clamp_text(text: &str, max: usize) -> String {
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

/// RGBA bytes (not premultiplied) as an egui colour.
pub(crate) fn to_color32(rgba: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// Where an item's label goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    /// Above the rectangle.
    Above,
    /// Inside the rectangle, at its top left: there is no room above (the screen's top edge).
    Inside,
}

/// A label goes above its rectangle, unless the rectangle is so near the top of the screen
/// (`0 <= y < LABEL_ROOM`) that the label would be cut off; then it goes inside.
pub(crate) fn placement(item: &OverlayItem) -> Placement {
    #[allow(clippy::cast_precision_loss)]
    let y = item.y as f32;
    if (0.0..LABEL_ROOM).contains(&y) {
        Placement::Inside
    } else {
        Placement::Above
    }
}

/// The window rectangle in screen points: the union of the items, with room above for the labels
/// that go above, and a small pad. `None` for no items.
pub(crate) fn scene_bounds(items: &[OverlayItem]) -> Option<Rect> {
    let mut bounds: Option<Rect> = None;
    for item in items {
        let mut rect = item.rect();
        if item.has_label() && placement(item) == Placement::Above {
            rect.min.y -= LABEL_ROOM;
        }
        bounds = Some(bounds.map_or(rect, |b| b.union(rect)));
    }
    bounds.map(|b| b.expand(PAD))
}

/// Where a label of `size` goes for an item drawn at `item` (window coordinates).
pub(crate) fn label_rect(item: Rect, size: egui::Vec2, placement: Placement, inset: f32) -> Rect {
    match placement {
        Placement::Above => Rect::from_min_size(pos2(item.left(), item.top() - size.y), size),
        Placement::Inside => Rect::from_min_size(item.min + vec2(inset, inset), size),
    }
}

/// The window settings: hidden until there is something to show, no decorations, transparent,
/// always on top, clicks pass through, not in the taskbar, not resizable, never the active window.
pub(crate) fn viewport_builder() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title("handsfree highlight")
        .with_visible(false)
        .with_inner_size([1.0, 1.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_mouse_passthrough(true)
        .with_taskbar(false)
        .with_resizable(false)
        .with_active(false)
}

/// What is on show.
#[derive(Debug, Clone)]
pub(crate) struct Scene {
    items: Vec<OverlayItem>,
    style: HighlightStyle,
    deadline: Instant,
    /// Changes with every call, so the window knows to move and resize.
    generation: u64,
}

/// Where the overlay window is in its life.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Status {
    /// [`Overlay::start`] has not been called (no tray).
    NotStarted,
    /// The thread is starting; the window does not exist yet.
    Starting,
    /// The window exists.
    Running,
    /// It cannot run, or it ended; the text says why.
    Failed(String),
}

/// The overlay's state, shared between the callers and the window thread.
pub(crate) struct Overlay {
    scene: Mutex<Option<Scene>>,
    ctx: Mutex<Option<egui::Context>>,
    status: Mutex<Status>,
    generation: AtomicU64,
}

/// The overlay of this process.
static GLOBAL: Overlay = Overlay::new();

/// Lock a mutex; a poisoned one still holds usable data.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Overlay {
    pub(crate) const fn new() -> Self {
        Self {
            scene: Mutex::new(None),
            ctx: Mutex::new(None),
            status: Mutex::new(Status::NotStarted),
            generation: AtomicU64::new(0),
        }
    }

    /// Why a call cannot be served, or `None` when it can (starting or running).
    fn unavailable(&self) -> Option<String> {
        match &*lock(&self.status) {
            Status::NotStarted => Some(
                "the highlight overlay is not running: it lives in the handsfree tray app"
                    .to_string(),
            ),
            Status::Failed(why) => Some(why.clone()),
            Status::Starting | Status::Running => None,
        }
    }

    /// Mark the overlay as starting (the thread is about to create the window).
    fn begin(&self) {
        *lock(&self.status) = Status::Starting;
    }

    /// The window exists: remember its context so a new scene can wake it.
    pub(crate) fn attach(&self, ctx: egui::Context) {
        *lock(&self.ctx) = Some(ctx);
        *lock(&self.status) = Status::Running;
    }

    /// The overlay cannot run (any more).
    fn fail(&self, why: String) {
        *lock(&self.status) = Status::Failed(why);
        *lock(&self.scene) = None;
        *lock(&self.ctx) = None;
    }

    fn wake(&self) {
        if let Some(ctx) = &*lock(&self.ctx) {
            ctx.request_repaint();
        }
    }

    /// Show `items` for `duration`, replacing what is shown.
    pub(crate) fn show(
        &self,
        items: &[OverlayItem],
        style: &HighlightStyle,
        duration: Duration,
    ) -> Result<(), GuiError> {
        if let Some(why) = self.unavailable() {
            return Err(GuiError(why));
        }
        validate_items(items).map_err(GuiError)?;
        if duration.is_zero() {
            return Err(GuiError(
                "the highlight duration must be greater than zero".to_string(),
            ));
        }
        let items = items
            .iter()
            .map(|i| OverlayItem {
                title: clamp_text(&i.title, MAX_TITLE_CHARS),
                descr: clamp_text(&i.descr, MAX_DESCR_CHARS),
                ..i.clone()
            })
            .collect();
        let generation = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        *lock(&self.scene) = Some(Scene {
            items,
            style: *style,
            deadline: Instant::now() + duration,
            generation,
        });
        self.wake();
        Ok(())
    }

    /// Hide everything. Succeeds when nothing is shown.
    pub(crate) fn hide(&self) -> Result<(), GuiError> {
        if let Some(why) = self.unavailable() {
            return Err(GuiError(why));
        }
        *lock(&self.scene) = None;
        self.wake();
        Ok(())
    }

    /// The scene to draw at `now`: an expired one is dropped.
    pub(crate) fn current(&self, now: Instant) -> Option<Scene> {
        let mut scene = lock(&self.scene);
        if scene.as_ref().is_some_and(|s| now >= s.deadline) {
            *scene = None;
        }
        scene.clone()
    }

    /// Start the window thread. Only the first call does anything.
    ///
    /// # Errors
    /// The session is Wayland or has no display, or the thread could not start.
    pub(crate) fn start(&'static self) -> Result<(), GuiError> {
        if *lock(&self.status) != Status::NotStarted {
            return Ok(());
        }
        if let Err(err) = highlight_supported() {
            self.fail(err.0.clone());
            return Err(err);
        }
        self.begin();
        std::thread::Builder::new()
            .name("handsfree-highlight".to_string())
            .spawn(move || {
                let result = run_window(self);
                let why = match result {
                    Ok(()) => "the highlight overlay window closed".to_string(),
                    Err(e) => format!("the highlight overlay window failed: {e}"),
                };
                tracing::warn!("{why}");
                self.fail(why);
            })
            .map(|_| ())
            .map_err(|e| {
                let why = format!("the highlight overlay thread could not start: {e}");
                self.fail(why.clone());
                GuiError(why)
            })
    }
}

/// The window on the calling thread, until it closes.
fn run_window(overlay: &'static Overlay) -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: viewport_builder(),
        event_loop_builder: Some(Box::new(|builder| {
            // The tray's GTK loop has the main thread, so this event loop runs on another one.
            #[cfg(target_os = "linux")]
            {
                use winit::platform::x11::EventLoopBuilderExtX11;
                builder.with_any_thread(true);
            }
            #[cfg(not(target_os = "linux"))]
            let _ = builder;
        })),
        ..Default::default()
    };
    eframe::run_native(
        "handsfree highlight",
        options,
        Box::new(move |cc| {
            overlay.attach(cc.egui_ctx.clone());
            Ok(Box::new(OverlayApp::new(overlay)))
        }),
    )
}

/// Draws the scene and moves, resizes, shows and hides the window.
struct OverlayApp {
    overlay: &'static Overlay,
    /// The generation whose geometry the window has.
    applied: Option<u64>,
    shown: bool,
}

impl OverlayApp {
    fn new(overlay: &'static Overlay) -> Self {
        Self {
            overlay,
            applied: None,
            shown: false,
        }
    }
}

impl eframe::App for OverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let Some(scene) = self.overlay.current(now) else {
            if self.shown {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.shown = false;
                self.applied = None;
            }
            ctx.request_repaint_after(IDLE_WAKE);
            return;
        };
        let Some(bounds) = scene_bounds(&scene.items) else {
            return;
        };
        if self.applied != Some(scene.generation) {
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(bounds.min));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(bounds.size()));
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            self.applied = Some(scene.generation);
            self.shown = true;
        }
        ctx.request_repaint_after(scene.deadline - now);
        draw_scene(ui, &scene, bounds.min);
    }
}

/// Draw every item of `scene` into `ui`, whose top left is the screen point `origin`.
pub(crate) fn draw_scene(ui: &egui::Ui, scene: &Scene, origin: Pos2) {
    let painter = ui.painter();
    let style = &scene.style;
    #[allow(clippy::cast_precision_loss)]
    let thickness = style.thickness as f32;
    let shift = ui.max_rect().min - origin;
    for item in &scene.items {
        let rect = item.rect().translate(shift);
        painter.rect_filled(rect, 0.0, to_color32(style.fill));
        painter.rect_stroke(
            rect.shrink(thickness / 2.0),
            0.0,
            egui::Stroke::new(thickness, to_color32(style.border)),
            egui::StrokeKind::Middle,
        );
        if item.has_label() {
            draw_label(painter, item, rect, style, thickness);
        }
    }
}

/// The label of one item: title, then description, on the label background.
fn draw_label(
    painter: &egui::Painter,
    item: &OverlayItem,
    rect: Rect,
    style: &HighlightStyle,
    inset: f32,
) {
    let text_color = to_color32(style.label_text);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = rect.width().clamp(LABEL_MIN_WIDTH, LABEL_MAX_WIDTH);
    job.wrap.max_rows = LABEL_MAX_ROWS;
    let part = |size: f32| egui::text::TextFormat {
        font_id: egui::FontId::proportional(size),
        color: text_color,
        ..Default::default()
    };
    if !item.title.is_empty() {
        job.append(&item.title, 0.0, part(14.0));
        if !item.descr.is_empty() {
            job.append("\n", 0.0, part(14.0));
        }
    }
    if !item.descr.is_empty() {
        job.append(&item.descr, 0.0, part(12.0));
    }
    let galley = painter.layout_job(job);
    let size = galley.size() + vec2(2.0 * LABEL_PADDING, 2.0 * LABEL_PADDING);
    let area = label_rect(rect, size, placement(item), inset);
    painter.rect_filled(area, 2.0, to_color32(style.label_background));
    painter.galley(
        area.min + vec2(LABEL_PADDING, LABEL_PADDING),
        galley,
        text_color,
    );
}

/// Start the overlay window thread (the tray calls this once). A session that cannot show it
/// (Wayland, no display) is reported and the tray carries on without an overlay.
///
/// # Errors
/// The session is unsupported or the thread could not start.
pub(crate) fn start_overlay() -> Result<(), GuiError> {
    GLOBAL.start()
}

/// Show `items` above all windows for `duration`, replacing what is shown. Positions are in
/// logical screen points (as egui uses them; the caller converts for a scaled display).
/// Titles and descriptions are cut at [`MAX_TITLE_CHARS`] and [`MAX_DESCR_CHARS`].
///
/// # Errors
/// The overlay is not running (no tray, Wayland, no display, or its window ended), the list is
/// empty or longer than [`MAX_ITEMS`], an item has no area, or `duration` is zero. Nothing is shown.
pub fn highlight_show(
    items: &[OverlayItem],
    style: &HighlightStyle,
    duration: Duration,
) -> Result<(), GuiError> {
    GLOBAL.show(items, style, duration)
}

/// Hide every highlighted item. Succeeds when nothing is shown.
///
/// # Errors
/// The overlay is not running.
pub fn highlight_hide() -> Result<(), GuiError> {
    GLOBAL.hide()
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
mod tests;
