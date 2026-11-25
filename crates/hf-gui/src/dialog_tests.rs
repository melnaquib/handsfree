#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::thread;

fn serial() -> std::sync::MutexGuard<'static, ()> {
    TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

const LONG: Option<Duration> = Some(Duration::from_secs(10));

fn wait_for(host: &mut DialogHost, n: usize) {
    while host.pending() < n {
        thread::sleep(Duration::from_millis(5));
    }
}

/// Show the oldest dialog, click `label`, and let the asker finish.
fn click(host: &mut DialogHost, label: &str) {
    let mut harness = Harness::new_ui(|ui| host.show(&ui.ctx().clone()));
    harness.run();
    harness.get_by_label(label).click();
    harness.run();
}

#[test]
fn confirm_is_true_only_for_yes() {
    let _g = serial();
    let mut host = install();
    for (label, want) in [("Yes", true), ("No", false)] {
        let t = thread::spawn(move || confirm("Title", "Open the file?", Icon::Question, LONG));
        wait_for(&mut host, 1);
        click(&mut host, label);
        assert_eq!(t.join().unwrap(), want, "{label}");
    }
}

#[test]
fn the_dialog_shows_the_message_and_both_buttons() {
    let _g = serial();
    let mut host = install();
    let t = thread::spawn(move || confirm("Sure?", "Run the macro?", Icon::Warning, LONG));
    wait_for(&mut host, 1);
    let mut harness = Harness::new_ui(|ui| host.show(&ui.ctx().clone()));
    harness.run();
    let _ = harness.get_by_label("Run the macro?");
    let _ = harness.get_by_label("Yes");
    harness.get_by_label("No").click();
    harness.run();
    drop(harness);
    assert!(!t.join().unwrap());
}

#[test]
fn a_text_input_reports_its_value_with_the_button() {
    let _g = serial();
    let mut host = install();
    let t = thread::spawn(move || {
        ask(
            "Name",
            "Name the macro",
            Icon::Question,
            Text::new("Name", "hello"),
            &[BUTTON_OK, BUTTON_CANCEL],
            BUTTON_OK,
            LONG,
        )
    });
    wait_for(&mut host, 1);
    click(&mut host, "OK");
    assert_eq!(
        t.join().unwrap(),
        Answer::Button {
            label: "OK".to_string(),
            value: "hello".to_string()
        }
    );
}

#[test]
fn nobody_answering_is_timed_out_and_not_a_yes() {
    let _g = serial();
    let mut host = install();
    let t = thread::spawn(move || {
        ask(
            "t",
            "m",
            Icon::Info,
            NoInput,
            &[BUTTON_YES, BUTTON_NO],
            BUTTON_NO,
            Some(Duration::from_millis(30)),
        )
    });
    assert_eq!(t.join().unwrap(), Answer::TimedOut);
    // The expired request must not stay on screen.
    thread::sleep(Duration::from_millis(40));
    assert_eq!(host.pending(), 0);
}

#[test]
fn a_gone_host_is_closed_and_confirm_says_no() {
    let _g = serial();
    let host = install();
    drop(host);
    assert!(!confirm("t", "m", Icon::Info, None));
    let answer = ask("t", "m", Icon::Info, NoInput, &[BUTTON_OK], BUTTON_OK, None);
    assert_eq!(answer, Answer::Closed);
}

#[test]
fn requests_are_shown_oldest_first() {
    let _g = serial();
    let mut host = install();
    let t1 = thread::spawn(move || confirm("one", "first", Icon::Info, LONG));
    wait_for(&mut host, 1);
    let t2 = thread::spawn(move || confirm("two", "second", Icon::Info, LONG));
    wait_for(&mut host, 2);
    click(&mut host, "Yes");
    assert!(t1.join().unwrap());
    assert_eq!(host.pending(), 1);
    click(&mut host, "No");
    assert!(!t2.join().unwrap());
}
