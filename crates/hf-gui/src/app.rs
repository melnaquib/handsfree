//! The egui application. It has no main window of its own: the viewport stays hidden and is shown
//! only while a dialog is open. It acts on what is chosen in the tray and only controls handsfree
//! itself; it adds no way to act on the desktop.

use crate::about::{self, AboutInfo};
use crate::dialog::DialogHost;
use crate::help::{default_search_dirs, open_help, SystemOpener};
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use crate::systray::Action;
use eframe::egui;
use hf_config::Settings;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use tray_icon::TrayIcon;

/// The handsfree application.
pub struct App {
    settings: Settings,
    settings_path: PathBuf,
    settings_dialog: Option<SettingsDialog>,
    about_open: bool,
    status: Option<String>,
    actions: Receiver<Action>,
    dialogs: DialogHost,
    visible: bool,
    /// Kept so the tray icon stays until the window closes.
    _tray: Option<TrayIcon>,
}

impl App {
    /// A window that takes `actions` from the tray and shows the `dialogs` asked for.
    #[must_use]
    pub fn new(
        settings: Settings,
        settings_path: PathBuf,
        actions: Receiver<Action>,
        dialogs: DialogHost,
        tray: Option<TrayIcon>,
    ) -> Self {
        Self {
            settings,
            settings_path,
            settings_dialog: None,
            about_open: false,
            status: None,
            actions,
            dialogs,
            visible: false,
            _tray: tray,
        }
    }

    /// Do what the tray chose. Returns `true` for Quit.
    fn act(&mut self, action: Action) -> bool {
        match action {
            Action::Quit => return true,
            Action::About => self.about_open = true,
            Action::Settings => {
                if self.settings_dialog.is_none() {
                    self.settings_dialog = Some(SettingsDialog::new(
                        &self.settings,
                        self.settings_path.clone(),
                    ));
                }
            }
            Action::Help => {
                self.status = open_help(
                    &SystemOpener,
                    &default_search_dirs(),
                    env!("CARGO_PKG_REPOSITORY"),
                )
                .err()
                .map(|e| format!("Help could not be opened: {e}"));
            }
        }
        false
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
        // Every chosen action is applied, even after a Quit.
        let mut quit = false;
        while let Ok(action) = self.actions.try_recv() {
            quit |= self.act(action);
        }
        if quit {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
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
mod tests;
