//! The egui application. Its one real window is the Settings dialog: it is minimized at start, the tray
//! brings it back, and closing it minimizes it again. About is a window of its own. The tray beside
//! it is in `systray.rs`. It only controls handsfree itself; it adds no way to act on the desktop.

use crate::about;
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use crate::systray::{self, Action, Tray};
use eframe::egui;
use hf_config::Settings;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

/// The window could not be opened or failed while running.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GuiError(pub String);

/// Open the handsfree tray and block until Quit.
///
/// # Errors
/// The window could not be created, for example there is no display.
pub fn run(settings: Settings, settings_path: PathBuf) -> Result<(), GuiError> {
    eframe::run_native(
        "handsfree",
        eframe::NativeOptions {
            viewport: viewport("handsfree settings", [420.0, 560.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            App::hide(&cc.egui_ctx);
            let (sender, actions) = mpsc::channel();
            let tray = systray::start(&sender, &cc.egui_ctx)
                .map_err(|err| tracing::warn!("{err}; there is no menu"))
                .ok();
            let dialog = SettingsDialog::new(&settings, settings_path);
            Ok(Box::new(App::new(dialog, actions, tray)))
        }),
    )
    .map_err(|e| GuiError(e.to_string()))
}

/// A window with the handsfree icon.
fn viewport(title: &str, size: [f32; 2]) -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(size);
    match systray::icon_rgba() {
        Ok((rgba, width, height)) => builder.with_icon(egui::IconData {
            rgba,
            width,
            height,
        }),
        Err(_) => builder,
    }
}

struct App {
    dialog: SettingsDialog,
    about_open: bool,
    /// Set by Quit, so closing the window is not mistaken for "hide it".
    quitting: bool,
    actions: Receiver<Action>,
    /// Kept so the tray icon stays until the app closes.
    _tray: Option<Tray>,
}

impl App {
    fn new(dialog: SettingsDialog, actions: Receiver<Action>, tray: Option<Tray>) -> Self {
        Self {
            dialog,
            about_open: false,
            quitting: false,
            actions,
            _tray: tray,
        }
    }

    /// Act on what the tray asked for.
    fn take_actions(&mut self, ctx: &egui::Context) {
        while let Ok(action) = self.actions.try_recv() {
            match action {
                Action::About => self.about_open = true,
                Action::Settings => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                Action::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    /// Put the Settings window away; it comes back from the tray.
    fn hide(ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        let mut done = false;
        let closed = ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("about"),
            viewport("About", [340.0, 220.0]),
            |ui, _| {
                done = about::show(ui);
                ui.ctx().input(|i| i.viewport().close_requested())
            },
        );
        self.about_open = !(closed || done);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.take_actions(&ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            Self::hide(&ctx);
        }
        match self.dialog.ui(ui) {
            DialogEvent::None => {}
            DialogEvent::Saved => Self::hide(&ctx),
            DialogEvent::Cancelled => {
                self.dialog.reset();
                Self::hide(&ctx);
            }
        }
        self.about_window(&ctx);
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
