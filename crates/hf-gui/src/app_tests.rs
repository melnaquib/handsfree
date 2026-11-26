use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::sync::mpsc::Sender;

fn app() -> (App, Sender<Action>) {
    let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
    let (sender, actions) = mpsc::channel();
    (App::new(Settings::default(), path, actions, None), sender)
}

#[test]
fn about_opens_once_and_shows_the_version() {
    let (mut a, sender) = app();
    sender.send(Action::About).unwrap();
    a.take_actions();
    a.take_actions();
    assert!(a.about_open);
    let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
    let _ = harness.get_by_label(concat!("Version ", env!("CARGO_PKG_VERSION")));
}

#[test]
fn settings_opens_headless() {
    let (mut a, sender) = app();
    sender.send(Action::Settings).unwrap();
    a.take_actions();
    let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
    let _ = harness.get_by_label("Save");
}
