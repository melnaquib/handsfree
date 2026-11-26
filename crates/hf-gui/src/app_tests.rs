use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::sync::mpsc::Sender;

fn app() -> (App, Sender<Action>) {
    let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
    let (sender, actions) = mpsc::channel();
    let dialog = SettingsDialog::new(&Settings::default(), path);
    (App::new(dialog, actions, None), sender)
}

#[test]
fn about_opens_and_shows_the_version() {
    let (mut a, sender) = app();
    sender.send(Action::About).unwrap();
    a.take_actions(&egui::Context::default());
    assert!(a.about_open);
    let harness = Harness::new_ui(|ui| a.about_window(&ui.ctx().clone()));
    let _ = harness.get_by_label(concat!("Version ", env!("CARGO_PKG_VERSION")));
}

#[test]
fn quit_is_remembered_so_closing_is_not_hiding() {
    let (mut a, sender) = app();
    assert!(!a.quitting);
    sender.send(Action::Quit).unwrap();
    a.take_actions(&egui::Context::default());
    assert!(a.quitting);
}
