use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn app() -> (App, Arc<Requests>, crate::dialog::Dialogs) {
    let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
    let requests = Arc::new(Requests::default());
    let (dialogs, host) = crate::dialog::channel();
    (
        App::new(Settings::default(), path, requests.clone(), host, None),
        requests,
        dialogs,
    )
}

#[test]
fn about_opens_once_and_shows_the_version() {
    let (mut a, requests, _d) = app();
    requests.about.store(true, Ordering::SeqCst);
    a.take_requests();
    a.take_requests();
    assert!(a.about_open);
    let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
    let _ = harness.get_by_label(&format!("Version {}", AboutInfo::current().version));
}

#[test]
fn settings_opens_headless() {
    let (mut a, requests, _d) = app();
    requests.settings.store(true, Ordering::SeqCst);
    a.take_requests();
    let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
    let _ = harness.get_by_label("Save");
}

#[test]
fn a_dialog_request_is_shown_and_only_the_window_can_answer() {
    let (mut a, _requests, dialogs) = app();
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
    let (mut a, requests, _d) = app();
    assert!(!a.visible && !a.anything_open());
    requests.about.store(true, Ordering::SeqCst);
    a.take_requests();
    assert!(a.anything_open());
    a.about_open = false;
    assert!(!a.anything_open());
}
