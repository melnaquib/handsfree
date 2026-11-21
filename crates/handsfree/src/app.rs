//! The egui application: a window with a menu built from [`crate::menu`].
//! It only controls handsfree itself; it adds no way to act on the desktop.

use crate::about::{self, AboutInfo};
use crate::menu::{menu_items, MenuAction};
use crate::settings::Settings;
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use eframe::egui;
use std::path::PathBuf;

/// What the app asks the shell to do after a menu choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Nothing.
    None,
    /// Close the window and stop handsfree.
    Quit,
}

/// The handsfree window.
#[derive(Debug)]
pub struct HandsfreeApp {
    settings: Settings,
    settings_path: PathBuf,
    settings_dialog: Option<SettingsDialog>,
    about_open: bool,
}

impl HandsfreeApp {
    /// An app showing `settings`, which the Settings dialog saves to `settings_path`.
    #[must_use]
    pub fn new(settings: Settings, settings_path: PathBuf) -> Self {
        Self {
            settings,
            settings_path,
            settings_dialog: None,
            about_open: false,
        }
    }

    /// Whether the Settings dialog is open.
    #[must_use]
    pub fn settings_dialog_open(&self) -> bool {
        self.settings_dialog.is_some()
    }

    /// Whether the About window is open.
    #[must_use]
    pub fn about_open(&self) -> bool {
        self.about_open
    }

    /// Map a menu action to its effect.
    #[must_use]
    pub fn apply(&mut self, action: MenuAction) -> Effect {
        match action {
            MenuAction::Quit => Effect::Quit,
            MenuAction::About => {
                self.about_open = true;
                Effect::None
            }
            MenuAction::Settings => {
                if self.settings_dialog.is_none() {
                    self.settings_dialog = Some(SettingsDialog::new(
                        &self.settings,
                        self.settings_path.clone(),
                    ));
                }
                Effect::None
            }
        }
    }

    /// Draw the dialogs that are open.
    pub fn windows(&mut self, ctx: &egui::Context) {
        self.about_window(ctx);
        self.settings_window(ctx);
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        let mut open = true;
        let mut close = false;
        egui::Window::new("About").open(&mut open).show(ctx, |ui| {
            close = about::show(ui, &AboutInfo::current());
        });
        if close || !open {
            self.about_open = false;
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.settings_dialog.as_mut() else {
            return;
        };
        let mut open = true;
        let mut event = DialogEvent::None;
        egui::Window::new("Settings")
            .open(&mut open)
            .show(ctx, |ui| {
                event = dialog.ui(ui);
            });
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

    /// Draw the menu bar; returns the effect of a click, if any.
    pub fn menu_bar(&mut self, ui: &mut egui::Ui) -> Effect {
        let mut effect = Effect::None;
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("handsfree", |ui| {
                for item in menu_items() {
                    if ui.button(item.label).clicked() {
                        effect = self.apply(item.action);
                        ui.close();
                    }
                }
            });
        });
        effect
    }
}

impl eframe::App for HandsfreeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.menu_bar(ui) == Effect::Quit {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ui.label("handsfree is running. MCP is served in the background.");
        self.windows(&ui.ctx().clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    fn app() -> HandsfreeApp {
        let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
        HandsfreeApp::new(Settings::default(), path)
    }

    #[test]
    fn quit_action_asks_to_quit() {
        assert_eq!(app().apply(MenuAction::Quit), Effect::Quit);
    }

    #[test]
    fn settings_action_opens_the_dialog() {
        let mut a = app();
        assert!(!a.settings_dialog_open());
        assert_eq!(a.apply(MenuAction::Settings), Effect::None);
        assert!(a.settings_dialog_open());
    }

    #[test]
    fn about_action_opens_one_window_and_shows_the_version() {
        let mut a = app();
        assert_eq!(a.apply(MenuAction::About), Effect::None);
        assert_eq!(a.apply(MenuAction::About), Effect::None);
        assert!(a.about_open());
        let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        let _ = harness.get_by_label(&format!("Version {}", AboutInfo::current().version));
    }

    #[test]
    fn open_dialog_is_shown_headless() {
        let mut a = app();
        let _ = a.apply(MenuAction::Settings);
        let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        let _ = harness.get_by_label("Save");
    }

    /// Headless: no window and no display needed.
    #[test]
    fn menu_shows_quit() {
        let mut app = app();
        let mut harness = Harness::new_ui(|ui| {
            app.menu_bar(ui);
        });
        harness.get_by_label("handsfree").click();
        harness.run();
        harness.get_by_label("Quit");
        harness.get_by_label("Settings…");
        harness.get_by_label("About handsfree");
    }
}
