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
