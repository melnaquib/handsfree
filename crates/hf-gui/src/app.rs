//! The egui application: a hidden root window that only runs the event loop, the tray beside it, and
//! About and Settings as windows of their own. What the tray menu chooses is applied here. It only
//! controls handsfree itself; it adds no way to act on the desktop.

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
            viewport: egui::ViewportBuilder::default().with_visible(false),
            ..Default::default()
        },
        Box::new(move |cc| {
            let (sender, actions) = mpsc::channel();
            let tray = systray::start(&sender, &cc.egui_ctx)
                .map_err(|err| tracing::warn!("{err}; there is no menu"))
                .ok();
            Ok(Box::new(App::new(settings, settings_path, actions, tray)))
        }),
    )
    .map_err(|e| GuiError(e.to_string()))
}

struct App {
    settings: Settings,
    settings_path: PathBuf,
    settings_dialog: Option<SettingsDialog>,
    about_open: bool,
    actions: Receiver<Action>,
    /// Kept so the tray icon stays until the app closes.
    _tray: Option<Tray>,
}

impl App {
    fn new(
        settings: Settings,
        settings_path: PathBuf,
        actions: Receiver<Action>,
        tray: Option<Tray>,
    ) -> Self {
        Self {
            settings,
            settings_path,
            settings_dialog: None,
            about_open: false,
            actions,
            _tray: tray,
        }
    }

    /// Act on what the tray asked for.
    fn take_actions(&mut self) {
        while let Ok(action) = self.actions.try_recv() {
            match action {
                Action::About => self.about_open = true,
                Action::Settings if self.settings_dialog.is_none() => {
                    self.settings_dialog = Some(SettingsDialog::new(
                        &self.settings,
                        self.settings_path.clone(),
                    ));
                }
                Action::Settings => {}
            }
        }
    }

    fn windows(&mut self, ctx: &egui::Context) {
        if self.about_open {
            let mut done = false;
            let closed = window(ctx, "About", |ui| done = about::show(ui));
            self.about_open = !(closed || done);
        }
        if let Some(dialog) = self.settings_dialog.as_mut() {
            let mut event = DialogEvent::None;
            let closed = window(ctx, "Settings", |ui| event = dialog.ui(ui));
            match event {
                DialogEvent::Saved(saved) => {
                    self.settings = *saved;
                    self.settings_dialog = None;
                }
                DialogEvent::Cancelled => self.settings_dialog = None,
                DialogEvent::None if closed => self.settings_dialog = None,
                DialogEvent::None => {}
            }
        }
    }
}

/// Show `content` in a window of its own; returns whether the user closed it.
fn window(ctx: &egui::Context, title: &str, mut content: impl FnMut(&mut egui::Ui)) -> bool {
    let mut builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([380.0, 320.0]);
    if let Ok((rgba, width, height)) = systray::icon_rgba() {
        builder = builder.with_icon(egui::IconData {
            rgba,
            width,
            height,
        });
    }
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(title), builder, |ui, _| {
        content(ui);
        ui.ctx().input(|i| i.viewport().close_requested())
    })
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.take_actions();
        let ctx = ui.ctx().clone();
        self.windows(&ctx);
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
