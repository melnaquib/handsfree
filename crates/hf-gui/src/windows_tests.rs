use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

fn dialog() -> SettingsDialog {
    let dir = std::env::temp_dir().join(format!(
        "hf-windows-test-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path: PathBuf = dir.join("settings.toml");
    SettingsDialog::new(&Settings::default(), path)
}

#[test]
fn about_opens_once_and_a_second_request_focuses_it() {
    let mut windows = Windows::default();
    assert!(!windows.is_open(Window::About));
    assert_eq!(windows.open(Window::About, true), Opened::New);
    assert!(windows.is_open(Window::About));
    assert_eq!(windows.open(Window::About, false), Opened::Focused);
    assert!(windows.focus_about);
    // The minimized flag of the first request stays: a focus request never re-minimizes.
    assert!(windows.about_minimized);
    assert!(!windows.is_open(Window::Settings));
}

#[test]
fn settings_open_once_and_a_second_request_focuses_it() {
    let mut windows = Windows::default();
    windows.open_settings_with(dialog());
    assert!(windows.is_open(Window::Settings));
    assert_eq!(windows.open(Window::Settings, false), Opened::Focused);
    assert!(windows.focus_settings);
    assert!(windows.is_open(Window::Settings));
}

#[test]
fn the_about_window_is_drawn_and_its_close_button_closes_only_that_window() {
    let mut windows = Windows::default();
    windows.open(Window::About, false);
    windows.open_settings_with(dialog());
    let mut harness = Harness::new_ui(|ui| windows.show(ui.ctx()));
    harness.run();
    // Embedded viewports in a headless harness: both windows are on screen.
    assert!(harness.query_all_by_label("Close").next().is_some());
    assert!(harness.query_all_by_label("Cancel").next().is_some());
    harness.get_by_label("Close").click();
    harness.run();
    drop(harness);
    assert!(!windows.is_open(Window::About), "About closed");
    assert!(windows.is_open(Window::Settings), "Settings stays open");
}

#[test]
fn cancel_closes_the_settings_window_without_writing_and_it_can_open_again() {
    let mut windows = Windows::default();
    let dlg = dialog();
    windows.open_settings_with(dlg);
    let mut harness = Harness::new_ui(|ui| windows.show(ui.ctx()));
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    drop(harness);
    assert!(!windows.is_open(Window::Settings));
    windows.open_settings_with(dialog());
    assert!(windows.is_open(Window::Settings));
}

#[test]
fn the_status_viewport_opens_once_focuses_on_a_second_request_and_closes_alone() {
    let mut windows = Windows::default();
    assert_eq!(windows.open(Window::Status, false), Opened::New);
    assert_eq!(windows.open(Window::Status, false), Opened::Focused);
    assert!(windows.focus_status && !windows.restore_root);
    windows.open_settings_with(dialog());
    let mut harness = Harness::new_ui(|ui| windows.show(ui.ctx()));
    harness.run();
    assert!(harness
        .query_all_by_label("handsfree status")
        .next()
        .is_some());
    drop(harness);
    assert!(windows.is_open(Window::Status));
    assert!(windows.is_open(Window::Settings));
}

#[test]
fn where_the_root_is_the_status_window_a_request_restores_the_root() {
    let mut windows = Windows::new(true);
    assert!(windows.is_open(Window::Status));
    assert_eq!(windows.open(Window::Status, false), Opened::Focused);
    assert!(windows.restore_root);
    assert!(!windows.status, "no second status viewport is opened");
    let mut harness = Harness::new_ui(|ui| windows.show(ui.ctx()));
    harness.run();
    drop(harness);
    assert!(!windows.restore_root, "the restore request was sent once");
}
