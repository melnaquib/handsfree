use super::*;
use std::time::Duration;

fn line(n: usize) -> LogLine {
    LogLine::new(
        SystemTime::UNIX_EPOCH + Duration::from_secs(3661),
        LogLevel::Info,
        "run-1",
        &format!("message {n}"),
    )
}

#[test]
fn the_ring_keeps_only_the_last_lines_and_never_grows_past_its_capacity() {
    let mut ring = LogRing::new(3);
    assert!(ring.is_empty());
    for n in 0..10 {
        ring.push(line(n));
        assert!(ring.len() <= 3);
    }
    let kept: Vec<String> = ring.snapshot().into_iter().map(|l| l.message).collect();
    assert_eq!(kept, ["message 7", "message 8", "message 9"]);
}

#[test]
fn a_ring_of_zero_keeps_one_line_and_a_huge_burst_stays_bounded() {
    let mut ring = LogRing::new(0);
    ring.push(line(1));
    ring.push(line(2));
    assert_eq!(ring.len(), 1);
    assert_eq!(ring.snapshot()[0].message, "message 2");
    let mut ring = LogRing::new(LOG_CAPACITY);
    for n in 0..(LOG_CAPACITY * 4) {
        ring.push(line(n));
    }
    assert_eq!(ring.len(), LOG_CAPACITY);
    assert_eq!(
        ring.snapshot()[0].message,
        format!("message {}", LOG_CAPACITY * 3)
    );
}

#[test]
fn the_global_ring_is_bounded_too() {
    let _lock = crate::log::TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for n in 0..(LOG_CAPACITY + 50) {
        log_push(line(n));
        assert!(log_snapshot().len() <= LOG_CAPACITY);
    }
}

#[test]
fn a_long_message_is_cut_and_control_characters_are_replaced() {
    let long = "x".repeat(MAX_MESSAGE_CHARS + 20);
    let l = LogLine::new(SystemTime::UNIX_EPOCH, LogLevel::Warn, "", &long);
    assert_eq!(l.message.chars().count(), MAX_MESSAGE_CHARS);
    assert!(l.message.ends_with('…'));
    let l = LogLine::new(
        SystemTime::UNIX_EPOCH,
        LogLevel::Warn,
        "",
        "a\nb\u{1b}[31mc",
    );
    assert!(!l.message.contains('\n') && !l.message.contains('\u{1b}'));
}

#[test]
fn a_line_reads_time_level_message() {
    assert_eq!(line(5).text(), "01:01:01 INFO  message 5");
    let w = LogLine::new(SystemTime::UNIX_EPOCH, LogLevel::Error, "r", "boom");
    assert_eq!(w.text(), "00:00:00 ERROR boom");
    assert_eq!(w.run_id, "r");
}

#[test]
fn clear_empties_the_ring_and_it_keeps_working() {
    let mut ring = LogRing::new(3);
    ring.push(line(1));
    ring.push(line(2));
    ring.clear();
    assert!(ring.is_empty());
    ring.push(line(3));
    assert_eq!(ring.snapshot()[0].message, "message 3");
}

#[test]
fn the_global_log_can_be_cleared() {
    let _lock = crate::log::TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // Other tests share the global log, so look only at a line of this test.
    log_push(LogLine::new(
        SystemTime::UNIX_EPOCH,
        LogLevel::Info,
        "",
        "global clear test line",
    ));
    assert!(log_snapshot()
        .iter()
        .any(|l| l.message == "global clear test line"));
    log_clear();
    assert!(!log_snapshot()
        .iter()
        .any(|l| l.message == "global clear test line"));
}

#[test]
fn the_copy_text_is_the_lines_as_shown_one_per_line() {
    let a = line(1);
    let b = LogLine::new(SystemTime::UNIX_EPOCH, LogLevel::Error, "r", "boom");
    assert_eq!(
        lines_text(&[a.clone(), b.clone()]),
        format!("{}\n{}", a.text(), b.text())
    );
    assert_eq!(lines_text(&[]), "");
    assert_eq!(lines_text(&[b]), "00:00:00 ERROR boom");
}
