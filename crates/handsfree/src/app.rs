//! The egui application: a window with a menu built from [`crate::menu`].
//! It only controls handsfree itself; it adds no way to act on the desktop.

use crate::about::{self, AboutInfo};
use crate::help::{default_search_dirs, open_help, Opener, SystemOpener};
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
    opener: Box<dyn Opener>,
    status: Option<String>,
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
            opener: Box::new(SystemOpener),
            status: None,
        }
    }

    /// Whether the Settings dialog is open.
    #[must_use]
    pub fn settings_dialog_open(&self) -> bool {
        self.settings_dialog.is_some()
    }

    /// Use another opener (tests use a fake so nothing is launched).
    #[must_use]
    pub fn with_opener(mut self, opener: Box<dyn Opener>) -> Self {
        self.opener = opener;
        self
    }

    /// The last status message (for example a failed Help).
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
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
            MenuAction::Help => {
                self.status = open_help(
                    self.opener.as_ref(),
                    &default_search_dirs(),
                    env!("CARGO_PKG_REPOSITORY"),
                )
                .err()
                .map(|e| format!("Help could not be opened: {e}"));
                Effect::None
            }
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

    #[derive(Debug, Default)]
    struct FakeOpener {
        opened: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        fail: bool,
    }
    impl Opener for FakeOpener {
        fn open(&self, target: &str) -> Result<(), String> {
            if self.fail {
                return Err("no opener".into());
            }
            self.opened.borrow_mut().push(target.to_string());
            Ok(())
        }
    }

    #[test]
    fn help_action_opens_a_target_with_the_opener() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let fake = FakeOpener {
            opened: opened.clone(),
            fail: false,
        };
        let mut a = app().with_opener(Box::new(fake));
        assert_eq!(a.apply(MenuAction::Help), Effect::None);
        assert_eq!(opened.borrow().len(), 1);
        assert!(a.status().is_none());
    }

    #[test]
    fn failed_help_shows_a_message() {
        let fake = FakeOpener {
            fail: true,
            ..FakeOpener::default()
        };
        let mut a = app().with_opener(Box::new(fake));
        let _ = a.apply(MenuAction::Help);
        assert_eq!(a.status(), Some("Help could not be opened: no opener"));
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
        harness.get_by_label("Help");
    }
}
