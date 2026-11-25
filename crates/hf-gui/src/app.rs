//! The egui application, set up as in the `tray-icon` egui example: a normal eframe window with the
//! tray beside it. What the tray menu chooses is applied here. It only controls handsfree itself;
//! it adds no way to act on the desktop.

use crate::about;
use crate::brand::brand;
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use crate::systray::{self, Handler, Tray};
use eframe::egui;
use hf_config::Settings;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

/// The window could not be opened or failed while running.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GuiError(pub String);

/// What the tray menu asks the app to do.
enum Action {
    About,
    Settings,
}

/// Open the handsfree tray and block until Quit.
///
/// # Errors
/// The window could not be created, for example there is no display.
pub fn run(settings: Settings, settings_path: PathBuf) -> Result<(), GuiError> {
    eframe::run_native(
        "handsfree",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            let (sender, actions) = mpsc::channel();
            let tray = systray::start(menu(&sender, &cc.egui_ctx))
                .map_err(|err| tracing::warn!("{err}; there is no menu"))
                .ok();
            Ok(Box::new(App::new(settings, settings_path, actions, tray)))
        }),
    )
    .map_err(|e| GuiError(e.to_string()))
}

/// The tray menu: About and Settings send an action and wake the app; Help and Quit act directly.
fn menu(sender: &Sender<Action>, ctx: &egui::Context) -> Vec<(&'static str, Handler)> {
    let send = |action: fn() -> Action| -> Handler {
        let (sender, ctx) = (sender.clone(), ctx.clone());
        Box::new(move || {
            let _ = sender.send(action());
            ctx.request_repaint();
        })
    };
    let ctx = ctx.clone();
    vec![
        ("Settings…", send(|| Action::Settings)),
        ("About handsfree", send(|| Action::About)),
        (
            "Help",
            Box::new(|| {
                if let Err(e) = opener::open_browser(&brand().help) {
                    tracing::warn!("help could not be opened: {e}");
                }
            }),
        ),
        (
            "Quit",
            Box::new(move || ctx.send_viewport_cmd(egui::ViewportCommand::Close)),
        ),
    ]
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
            let mut open = true;
            let mut close = false;
            egui::Window::new("About")
                .open(&mut open)
                .show(ctx, |ui| close = about::show(ui));
            self.about_open = open && !close;
        }
        if let Some(dialog) = self.settings_dialog.as_mut() {
            let mut open = true;
            let mut event = DialogEvent::None;
            egui::Window::new("Settings")
                .open(&mut open)
                .show(ctx, |ui| event = dialog.ui(ui));
            match event {
                DialogEvent::Saved(saved) => {
                    self.settings = *saved;
                    self.settings_dialog = None;
                }
                DialogEvent::Cancelled => self.settings_dialog = None,
                DialogEvent::None if !open => self.settings_dialog = None,
                DialogEvent::None => {}
            }
        }
    }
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
