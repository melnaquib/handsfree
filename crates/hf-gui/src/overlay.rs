//! The highlight overlay inside the running tray app: one transparent, click-through,
//! always-on-top window that draws every highlighted item (rectangle, optional title and
//! description) and is hidden when there is nothing to show.
//!
//! The window is created once, when the tray starts, and egui runs on the main thread (winit needs
//! it on some platforms); the tray's GTK loop runs on a thread of its own and reaches the main
//! thread through a channel (see `mainloop.rs`). A winit event loop cannot be created twice in a
//! process, so the window is never destroyed: it is hidden when idle and moved and resized for each
//! call. It works where a client may place a window at absolute coordinates and keep it on top
//! (X11); on Wayland and XWayland it reports "unsupported" instead of drawing in the wrong place.
//! It takes no input and sends none.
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

/// The root window where the overlay is unsupported (Wayland): an ordinary, decorated, visible
/// "handsfree status" window with the run log. It is visible at start. Closing it must not end the
/// egui loop (every dialog is a viewport of it), so a close request minimizes it instead; Wayland
/// lets a client minimize itself but never restore itself, so it can then only request attention.
pub(crate) fn status_root_viewport() -> egui::ViewportBuilder {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("handsfree status")
        .with_inner_size([560.0, 380.0]);
    if let Some((rgba, width, height)) = crate::app::icon_rgba() {
        viewport = viewport.with_icon(egui::IconData {
            rgba,
            width,
            height,
        });
    }
    viewport
}

/// What the status root window does with a close request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseAction {
    /// Nothing was asked.
    None,
    /// Refuse the close and minimize the window.
    Minimize,
    /// Let it close: the app is quitting.
    Allow,
}

/// A close request on the status root minimizes the window, unless the app is quitting (Quit closes
/// the root through the same request and must go through).
pub(crate) fn close_action(close_requested: bool, quitting: bool) -> CloseAction {
    match (close_requested, quitting) {
        (false, _) => CloseAction::None,
        (true, true) => CloseAction::Allow,
        (true, false) => CloseAction::Minimize,
    }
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
fn lock<T: ?Sized>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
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
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn begin(&self) {
        *lock(&self.status) = Status::Starting;
    }

    /// The window exists: remember its context so a new scene can wake it.
    pub(crate) fn attach(&self, ctx: egui::Context) {
        *lock(&self.ctx) = Some(ctx);
        *lock(&self.status) = Status::Running;
    }

    /// The window exists, but only as the status window (and for Settings and About): the overlay
    /// stays unavailable, with the reason from [`Overlay::fail`].
    #[cfg(target_os = "linux")]
    fn attach_windows_only(&self, ctx: egui::Context) {
        *lock(&self.ctx) = Some(ctx);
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

    /// Wake the window (from any thread) so it draws a new scene or handles a message.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn wake_ui(&self) {
        self.wake();
    }
}

/// The messages the tray thread sends to the main loop are handled by this in the app, so egui
/// needs no polling: the sender wakes it with `request_repaint`.
#[cfg(target_os = "linux")]
pub(crate) struct UiLoop {
    pub(crate) rx: std::sync::Arc<Mutex<std::sync::mpsc::Receiver<crate::mainloop::UiMsg>>>,
    pub(crate) host: std::sync::Arc<Mutex<dyn crate::mainloop::Host>>,
    /// The tray's Settings and About windows, drawn as viewports each frame.
    pub(crate) windows: std::sync::Arc<Mutex<crate::windows::Windows>>,
    /// Set when a message ended the loop.
    pub(crate) result: std::sync::Arc<Mutex<Option<Result<(), GuiError>>>>,
}

/// Run the overlay window on the calling thread (the main thread) until it closes, handling the
/// tray's messages in its frames. Returns `Some(result)` when a message (Quit, a failed tray) ended
/// the loop, and `None` when there is no window (unsupported session) or it ended or could not start;
/// the caller then keeps handling messages without egui.
#[cfg(target_os = "linux")]
pub(crate) fn run_on_main(ui_loop: UiLoop) -> Option<Result<(), GuiError>> {
    let overlay = &GLOBAL;
    let supported = highlight_supported();
    if !crate::mainloop::has_display() {
        overlay.fail(supported.err().map_or_else(String::new, |e| e.0));
        return None;
    }
    // Where the overlay works (X11) the root window is the hidden overlay window. Where it does not
    // (Wayland) the root is a real, ordinary, visible "handsfree status" window that
    // shows the run log: a compositor rejected a transparent 1x1 root, so this is an experiment in
    // whether a real window makes it accept the viewports of Settings and About.
    let status_root = supported.is_err();
    match &supported {
        Err(err) => overlay.fail(err.0.clone()),
        Ok(()) => overlay.begin(),
    }
    let result = std::sync::Arc::clone(&ui_loop.result);
    let options = eframe::NativeOptions {
        viewport: if status_root {
            status_root_viewport()
        } else {
            viewport_builder()
        },
        ..Default::default()
    };
    let ran = eframe::run_native(
        "handsfree highlight",
        options,
        Box::new(move |cc| {
            if status_root {
                overlay.attach_windows_only(cc.egui_ctx.clone());
            } else {
                overlay.attach(cc.egui_ctx.clone());
            }
            let mut app = OverlayApp::new(overlay);
            app.root_status = status_root;
            app.ui_loop = Some(ui_loop);
            Ok(Box::new(app))
        }),
    );
    let why = match ran {
        Ok(()) => "the highlight overlay window closed".to_string(),
        Err(e) => format!("the highlight overlay window failed: {e}"),
    };
    let ended = lock(&result).take();
    if ended.is_none() {
        if status_root {
            // The overlay was already unavailable for its own reason; keep that reason.
            tracing::error!("the status window ended unexpectedly: {why}");
        } else {
            tracing::warn!("{why}");
            overlay.fail(why);
        }
    }
    ended
}

/// Draws the scene and moves, resizes, shows and hides the window.
struct OverlayApp {
    overlay: &'static Overlay,
    /// The generation whose geometry the window has.
    applied: Option<u64>,
    shown: bool,
    /// The root window is the status window (Wayland), not the overlay window.
    root_status: bool,
    /// The tray's messages, handled in each frame (Linux).
    #[cfg(target_os = "linux")]
    ui_loop: Option<UiLoop>,
}

impl OverlayApp {
    fn new(overlay: &'static Overlay) -> Self {
        Self {
            overlay,
            applied: None,
            shown: false,
            root_status: false,
            #[cfg(target_os = "linux")]
            ui_loop: None,
        }
    }
}

#[cfg(target_os = "linux")]
impl OverlayApp {
    /// Handle what the tray thread sent; a message that ends the loop closes the window.
    fn handle_messages(&mut self, ctx: &egui::Context) {
        let Some(ui_loop) = &mut self.ui_loop else {
            return;
        };
        let rx = lock(&ui_loop.rx);
        while let Ok(msg) = rx.try_recv() {
            let flow = crate::mainloop::dispatch(msg, &mut *lock(&ui_loop.host));
            if let crate::mainloop::Flow::Stop(result) = flow {
                *lock(&ui_loop.result) = Some(result);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                break;
            }
        }
    }
}

impl OverlayApp {
    /// One frame of the status root window: the run log. A close request minimizes the window and
    /// is cancelled, so the loop (and every dialog) goes on, except when the app is quitting.
    fn status_frame(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        crate::app::theme(ctx);
        let quitting = self
            .ui_loop
            .as_ref()
            .is_some_and(|l| lock(&l.result).is_some());
        match close_action(ctx.input(|i| i.viewport().close_requested()), quitting) {
            CloseAction::Minimize => {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            CloseAction::None | CloseAction::Allow => {}
        }
        #[cfg(target_os = "linux")]
        crate::status::show(ui);
        #[cfg(not(target_os = "linux"))]
        let _ = ui;
    }
}

impl eframe::App for OverlayApp {
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        if self.root_status {
            egui::Rgba::from(visuals.panel_fill).to_array()
        } else {
            egui::Rgba::TRANSPARENT.to_array()
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        #[cfg(target_os = "linux")]
        {
            self.handle_messages(&ctx);
            if let Some(ui_loop) = &self.ui_loop {
                lock(&ui_loop.windows).show(&ctx);
            }
        }
        if self.root_status {
            self.status_frame(ui, &ctx);
            return;
        }
        let now = Instant::now();
        let Some(scene) = self.overlay.current(now) else {
            if self.shown {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.shown = false;
                self.applied = None;
            }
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

/// Wake the overlay window from any thread, so it handles a message from the tray thread.
#[cfg(target_os = "linux")]
pub(crate) fn wake_ui() {
    GLOBAL.wake_ui();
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
