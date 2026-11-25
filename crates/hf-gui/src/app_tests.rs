use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn app() -> (App, Arc<Requests>) {
    let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
    let requests = Arc::new(Requests::default());
    (
        App::new(
            Settings::default(),
            path,
            requests.clone(),
            crate::dialog::detached(),
            None,
        ),
        requests,
    )
}

#[test]
fn about_opens_once_and_shows_the_version() {
    let (mut a, requests) = app();
    requests.about.store(true, Ordering::SeqCst);
    a.take_requests();
    a.take_requests();
    assert!(a.about_open);
    let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
    let _ = harness.get_by_label(&format!("Version {}", AboutInfo::current().version));
}

#[test]
fn settings_opens_headless() {
    let (mut a, requests) = app();
    requests.settings.store(true, Ordering::SeqCst);
    a.take_requests();
    let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
    let _ = harness.get_by_label("Save");
}

#[test]
fn there_is_no_main_window_only_open_dialogs_show_one() {
    let (mut a, requests) = app();
    assert!(!a.visible && !a.anything_open());
    requests.about.store(true, Ordering::SeqCst);
    a.take_requests();
    assert!(a.anything_open());
    a.about_open = false;
    assert!(!a.anything_open());
}
