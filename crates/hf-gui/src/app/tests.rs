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

#[test]
fn there_is_no_main_window_only_open_dialogs_show_one() {
    let (mut a, _tx, _d) = app();
    assert!(!a.visible && !a.anything_open());
    a.act(Action::About);
    assert!(a.anything_open());
    a.about_open = false;
    assert!(!a.anything_open());
}
