use super::*;
use crate::log::log_push;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::time::SystemTime;

#[test]
fn the_header_names_the_newest_run_id() {
    assert_eq!(header(&[]), "No run id yet");
    let a = LogLine::new(SystemTime::UNIX_EPOCH, LogLevel::Info, "run-a", "one");
    let b = LogLine::new(SystemTime::UNIX_EPOCH, LogLevel::Info, "", "two");
    assert_eq!(header(&[a.clone(), b.clone()]), "Run run-a");
    let c = LogLine::new(SystemTime::UNIX_EPOCH, LogLevel::Warn, "run-c", "three");
    assert_eq!(header(&[a, b, c]), "Run run-c");
}

#[test]
fn the_window_shows_the_title_the_run_id_and_the_log_lines() {
    let _lock = crate::log::TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    log_push(LogLine::new(
        SystemTime::UNIX_EPOCH,
        LogLevel::Warn,
        "run-status-test",
        "status test line",
    ));
    let harness = Harness::new_ui(show);
    let _ = harness.get_by_label("handsfree status");
    let _ = harness.get_by_label("00:00:00 WARN  status test line");
    assert!(harness.query_all_by_label_contains("Run ").next().is_some());
}

#[test]
fn the_window_has_copy_and_clear_buttons_and_clear_empties_the_log() {
    let _lock = crate::log::TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    use crate::log::{log_push, log_snapshot};
    log_push(LogLine::new(
        SystemTime::UNIX_EPOCH,
        LogLevel::Info,
        "run-clear",
        "line to clear",
    ));
    let mut harness = Harness::new_ui(show);
    let _ = harness.get_by_label("Copy");
    harness.get_by_label("Clear").click();
    harness.run();
    drop(harness);
    assert!(!log_snapshot().iter().any(|l| l.message == "line to clear"));
}
