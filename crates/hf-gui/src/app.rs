//! The standalone Settings and About windows (`handsfree test settings`, `handsfree test about`,
//! test commands to try them without the tray, never started by the tray). Each is a plain eframe window of
//! its own process that ends when the user is done with it. With the tray running, the same content is shown as viewports of its one egui loop (see
//! `windows.rs`).

use crate::about;
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use eframe::egui;
use elegance::Theme;
use hf_brand::ICON_PNG;
use hf_config::{settings_path, Settings};

/// The window could not be opened or failed while running.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GuiError(pub String);

/// The brand icon as RGBA pixels with its width and height.
pub(crate) fn icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(ICON_PNG))
        .read_info()
        .ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    pixels.truncate(info.buffer_size());
    Some((pixels, info.width, info.height))
}

/// The handsfree look: the light or dark theme that matches the system.
pub(crate) fn theme(ctx: &egui::Context) {
    match ctx.theme() {
        egui::Theme::Dark => Theme::slate(),
        egui::Theme::Light => Theme::frost(),
    }
    .install(ctx);
}

/// Run `app` in a window until it closes.
fn show(
    title: &str,
    size: [f32; 2],
    minimized: bool,
    app: impl eframe::App + 'static,
) -> Result<(), GuiError> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(size);
    if let Some((rgba, width, height)) = icon_rgba() {
        viewport = viewport.with_icon(egui::IconData {
            rgba,
            width,
            height,
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(move |cc| {
            if minimized {
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| GuiError(e.to_string()))
}

/// The Settings window: edits the settings file; closes on Save or Cancel. It starts minimized when
/// asked, so it waits in the dock.
///
/// # Errors
/// The settings file could not be read, or the window could not be created.
pub fn settings_window(minimized: bool) -> Result<(), GuiError> {
    let path = settings_path().map_err(|e| GuiError(e.to_string()))?;
    let current = Settings::load_from(&path).map_err(|e| GuiError(e.to_string()))?;
    show(
        "handsfree settings",
        [520.0, 620.0],
        minimized,
        SettingsApp(SettingsDialog::new(&current, path)),
    )
}

/// The About window. It starts minimized when `minimized` is set.
///
/// # Errors
/// The window could not be created.
pub fn about_window(minimized: bool) -> Result<(), GuiError> {
    show("About handsfree", [360.0, 330.0], minimized, AboutApp)
}

struct SettingsApp(SettingsDialog);

impl SettingsApp {
    /// Draw the dialog; true when the window should close.
    fn draw(&mut self, ui: &mut egui::Ui) -> bool {
        match self.0.ui(ui) {
            DialogEvent::None => false,
            DialogEvent::Saved | DialogEvent::Cancelled => true,
        }
    }
}

impl eframe::App for SettingsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme(ui.ctx());
        if self.draw(ui) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

struct AboutApp;

impl eframe::App for AboutApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme(ui.ctx());
        if about::show(ui) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
