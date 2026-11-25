//! The egui application. It has no main window of its own: the viewport stays hidden and is shown
//! only while a dialog is open. What the tray menu chooses is applied here. It only controls
//! handsfree itself; it adds no way to act on the desktop.

use crate::about::{self, AboutInfo};
use crate::dialog::DialogHost;
use crate::help::{default_search_dirs, open_help, SystemOpener};
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use crate::systray::{self, Handler};
use eframe::egui;
use hf_config::Settings;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tray_icon::TrayIcon;

/// The window could not be opened or failed while running.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GuiError(pub String);

/// What the tray asked for since the last frame.
#[derive(Debug, Default)]
struct Requests {
    about: AtomicBool,
    settings: AtomicBool,
    help: AtomicBool,
}

/// Open the handsfree tray and block until Quit. `dialogs` are shown when asked for.
///
/// # Errors
/// The window could not be created, for example there is no display.
pub fn run(
    settings: Settings,
    settings_path: PathBuf,
    dialogs: DialogHost,
) -> Result<(), GuiError> {
    eframe::run_native(
        "handsfree",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_visible(false),
            ..Default::default()
        },
        Box::new(move |cc| {
            let requests = Arc::new(Requests::default());
            let tray = systray::start(menu(&requests, &cc.egui_ctx))
                .map_err(|err| tracing::warn!("{err}; there is no menu"))
                .ok();
            Ok(Box::new(App::new(
                settings,
                settings_path,
                requests,
                dialogs,
                tray,
            )))
        }),
    )
    .map_err(|e| GuiError(e.to_string()))
}

/// The tray menu: each entry raises its flag and wakes the app.
fn menu(requests: &Arc<Requests>, ctx: &egui::Context) -> Vec<(&'static str, Handler)> {
    let raise = |flag: fn(&Requests) -> &AtomicBool| -> Handler {
        let (requests, ctx) = (requests.clone(), ctx.clone());
        Box::new(move || {
            flag(&requests).store(true, Ordering::SeqCst);
            ctx.request_repaint();
        })
    };
    let ctx = ctx.clone();
    vec![
        ("Settings…", raise(|r| &r.settings)),
        ("About handsfree", raise(|r| &r.about)),
        ("Help", raise(|r| &r.help)),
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
    status: Option<String>,
    requests: Arc<Requests>,
    dialogs: DialogHost,
    visible: bool,
    /// Kept so the tray icon stays until the app closes.
    _tray: Option<TrayIcon>,
}

impl App {
    fn new(
        settings: Settings,
        settings_path: PathBuf,
        requests: Arc<Requests>,
        dialogs: DialogHost,
        tray: Option<TrayIcon>,
    ) -> Self {
        Self {
            settings,
            settings_path,
            settings_dialog: None,
            about_open: false,
            status: None,
            requests,
            dialogs,
            visible: false,
            _tray: tray,
        }
    }

    /// Act on what the tray asked for.
    fn take_requests(&mut self) {
        if self.requests.about.swap(false, Ordering::SeqCst) {
            self.about_open = true;
        }
        if self.requests.settings.swap(false, Ordering::SeqCst) && self.settings_dialog.is_none() {
            self.settings_dialog = Some(SettingsDialog::new(
                &self.settings,
                self.settings_path.clone(),
            ));
        }
        if self.requests.help.swap(false, Ordering::SeqCst) {
            self.status = open_help(
                &SystemOpener,
                &default_search_dirs(),
                env!("CARGO_PKG_REPOSITORY"),
            )
            .err()
            .map(|e| format!("Help could not be opened: {e}"));
        }
    }

    fn anything_open(&mut self) -> bool {
        self.about_open
            || self.settings_dialog.is_some()
            || self.status.is_some()
            || self.dialogs.pending() > 0
    }

    fn windows(&mut self, ctx: &egui::Context) {
        self.dialogs.show(ctx);
        if let Some(status) = &self.status {
            let mut open = true;
            egui::Window::new("Help")
                .open(&mut open)
                .show(ctx, |ui| ui.colored_label(egui::Color32::RED, status));
            if !open {
                self.status = None;
            }
        }
        if self.about_open {
            let mut open = true;
            let mut close = false;
            egui::Window::new("About").open(&mut open).show(ctx, |ui| {
                close = about::show(ui, &AboutInfo::current());
            });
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
        self.take_requests();
        let ctx = ui.ctx().clone();
        self.windows(&ctx);
        let want = self.anything_open();
        if want != self.visible {
            self.visible = want;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(want));
        }
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
