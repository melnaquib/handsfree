#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::thread;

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
    let (dialogs, mut host) = channel();
    for (label, want) in [("Yes", true), ("No", false)] {
        let d = dialogs.clone();
        let t = thread::spawn(move || d.confirm("Title", "Open the file?", Icon::Question, LONG));
        wait_for(&mut host, 1);
        click(&mut host, label);
        assert_eq!(t.join().unwrap(), want, "{label}");
    }
}

#[test]
fn the_dialog_shows_the_message_and_both_buttons() {
    let (dialogs, mut host) = channel();
    let t = thread::spawn(move || dialogs.confirm("Sure?", "Run the macro?", Icon::Warning, LONG));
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
    let (dialogs, mut host) = channel();
    let t = thread::spawn(move || {
        dialogs.ask(
            "Name",
            "Name the macro",
            Icon::Question,
            Text::new("Name", "hello"),
            &[Button::OK, Button::CANCEL],
            "ok",
            LONG,
        )
    });
    wait_for(&mut host, 1);
    click(&mut host, "OK");
    assert_eq!(
        t.join().unwrap(),
        Answer::Button {
            id: "ok",
            value: "hello".to_string()
        }
    );
}

#[test]
fn nobody_answering_is_timed_out_and_not_a_yes() {
    let (dialogs, mut host) = channel();
    let t = thread::spawn(move || {
        dialogs.ask(
            "t",
            "m",
            Icon::Info,
            NoInput,
            &[Button::YES, Button::NO],
            "no",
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
    let (dialogs, host) = channel();
    drop(host);
    assert!(!dialogs.confirm("t", "m", Icon::Info, None));
    let answer = dialogs.ask("t", "m", Icon::Info, NoInput, &[Button::OK], "ok", None);
    assert_eq!(answer, Answer::Closed);
}

#[test]
fn requests_are_shown_oldest_first() {
    let (dialogs, mut host) = channel();
    let d1 = dialogs.clone();
    let t1 = thread::spawn(move || d1.confirm("one", "first", Icon::Info, LONG));
    wait_for(&mut host, 1);
    let t2 = thread::spawn(move || dialogs.confirm("two", "second", Icon::Info, LONG));
    wait_for(&mut host, 2);
    click(&mut host, "Yes");
    assert!(t1.join().unwrap());
    assert_eq!(host.pending(), 1);
    click(&mut host, "No");
    assert!(!t2.join().unwrap());
}

#[test]
fn the_approver_grants_only_on_yes() {
    let (dialogs, mut host) = channel();
    let approver = DialogApprover::new(dialogs);
    let request = Request {
        kind: ActionKind::Handoff,
        message: "go?".into(),
    };
    for (label, want) in [("Yes", DriverAnswer::Grant), ("No", DriverAnswer::Deny)] {
        let a = approver.clone();
        let r = request.clone();
        let t = thread::spawn(move || Approver::ask(&a, &r, Duration::from_secs(10)));
        wait_for(&mut host, 1);
        click(&mut host, label);
        assert_eq!(t.join().unwrap(), want, "{label}");
    }
    assert_eq!(
        Approver::ask(&approver, &request, Duration::from_millis(20)),
        DriverAnswer::TimedOut
    );
}
