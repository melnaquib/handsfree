//! The egui application: a window with a menu built from [`crate::menu`].
//! It only controls handsfree itself; it adds no way to act on the desktop.

use crate::menu::{menu_items, MenuAction};
use eframe::egui;

/// What the app asks the shell to do after a menu choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Nothing.
    None,
    /// Close the window and stop handsfree.
    Quit,
}

/// The handsfree window.
#[derive(Debug, Default)]
pub struct HandsfreeApp;

impl HandsfreeApp {
    /// Map a menu action to its effect.
    #[must_use]
    pub fn apply(&mut self, action: MenuAction) -> Effect {
        match action {
            MenuAction::Quit => Effect::Quit,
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    #[test]
    fn quit_action_asks_to_quit() {
        assert_eq!(HandsfreeApp.apply(MenuAction::Quit), Effect::Quit);
    }

    /// Headless: no window and no display needed.
    #[test]
    fn menu_shows_quit() {
        let mut app = HandsfreeApp;
        let mut harness = Harness::new_ui(|ui| {
            app.menu_bar(ui);
        });
        harness.get_by_label("handsfree").click();
        harness.run();
        harness.get_by_label("Quit");
    }
}
