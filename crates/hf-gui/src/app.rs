//! The egui application: a window that shows the dialogs and acts on what is chosen in the tray.
//! It only controls handsfree itself; it adds no way to act on the desktop.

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

/// The handsfree window.
pub struct App {
    settings: Settings,
    settings_path: PathBuf,
    settings_dialog: Option<SettingsDialog>,
    about_open: bool,
    status: Option<String>,
    actions: Receiver<Action>,
    dialogs: DialogHost,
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

    fn windows(&mut self, ctx: &egui::Context) {
        self.dialogs.show(ctx);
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
        ui.label("handsfree is running. MCP is served in the background.");
        if let Some(status) = &self.status {
            ui.colored_label(egui::Color32::RED, status);
        }
        self.windows(&ui.ctx().clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;
    use std::sync::mpsc::{channel, Sender};

    fn app() -> (App, Sender<Action>, crate::dialog::Dialogs) {
        let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
        let (tx, rx) = channel();
        let (dialogs, host) = crate::dialog::channel();
        (
            App::new(Settings::default(), path, rx, host, None),
            tx,
            dialogs,
        )
    }

    #[test]
    fn only_quit_asks_to_close() {
        let (mut a, _tx, _d) = app();
        for action in [Action::About, Action::Settings] {
            assert!(!a.act(action));
        }
        assert!(a.act(Action::Quit));
    }

    #[test]
    fn about_opens_once_and_shows_the_version() {
        let (mut a, _tx, _d) = app();
        a.act(Action::About);
        a.act(Action::About);
        let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        let _ = harness.get_by_label(&format!("Version {}", AboutInfo::current().version));
    }

    #[test]
    fn settings_opens_headless() {
        let (mut a, _tx, _d) = app();
        a.act(Action::Settings);
        let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        let _ = harness.get_by_label("Save");
    }

    #[test]
    fn a_dialog_request_is_shown_and_only_the_window_can_answer() {
        let (mut a, _tx, dialogs) = app();
        let asker = std::thread::spawn(move || {
            dialogs.confirm(
                "Approval needed",
                "Run the macro?",
                crate::dialog::Icon::Question,
                Some(std::time::Duration::from_secs(10)),
            )
        });
        let mut harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        for _ in 0..100 {
            harness.run();
            if harness.query_by_label("Run the macro?").is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        harness.get_by_label("Yes").click();
        harness.run();
        drop(harness);
        assert!(asker.join().unwrap());
    }
}
