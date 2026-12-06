use super::*;

#[derive(Default)]
struct Fake {
    opened: Vec<Vec<String>>,
    tests: u32,
}

impl Host for Fake {
    fn open(&mut self, args: &[&str]) {
        self.opened
            .push(args.iter().map(|a| (*a).to_string()).collect());
    }
    fn highlight_test(&mut self) {
        self.tests += 1;
    }
}

#[test]
fn quit_stops_with_success() {
    let mut host = Fake::default();
    assert!(matches!(
        dispatch(UiMsg::Quit, &mut host),
        Flow::Stop(Ok(()))
    ));
}

#[test]
fn open_and_the_highlight_test_go_to_the_host_and_the_loop_goes_on() {
    let mut host = Fake::default();
    assert!(matches!(
        dispatch(UiMsg::Open(&["settings"]), &mut host),
        Flow::Continue
    ));
    assert!(matches!(
        dispatch(UiMsg::HighlightTest, &mut host),
        Flow::Continue
    ));
    assert_eq!(host.opened, vec![vec!["settings".to_string()]]);
    assert_eq!(host.tests, 1);
}

#[test]
fn a_failed_or_ended_tray_stops_with_an_error_that_says_why() {
    let mut host = Fake::default();
    let Flow::Stop(Err(e)) = dispatch(UiMsg::TrayEnded(Err("no display".into())), &mut host) else {
        panic!("expected an error");
    };
    assert!(
        e.0.contains("system tray") && e.0.contains("no display"),
        "{e}"
    );
    let Flow::Stop(Err(e)) = dispatch(UiMsg::TrayEnded(Ok(())), &mut host) else {
        panic!("an unexpected end is an error too");
    };
    assert!(e.0.contains("unexpectedly"), "{e}");
}

#[test]
fn a_panic_on_the_tray_thread_is_reported_as_a_message() {
    let (tx, rx) = channel();
    let handle = std::thread::spawn(move || {
        let _guard = EndGuard { tx, done: false };
        let boom: Option<u8> = None;
        // Unwinds, so the guard is dropped without being marked done.
        assert!(boom.is_some(), "tray thread boom");
    });
    assert!(handle.join().is_err());
    assert_eq!(
        rx.recv().unwrap(),
        UiMsg::TrayEnded(Err("the tray thread panicked".to_string()))
    );
}

#[test]
fn a_tray_thread_that_finished_normally_sends_nothing_from_its_guard() {
    let (tx, rx) = channel();
    drop(EndGuard { tx, done: true });
    assert!(rx.try_recv().is_err());
}
