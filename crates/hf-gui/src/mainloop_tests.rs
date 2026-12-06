use super::*;

#[derive(Default)]
struct Fake {
    opened: Vec<(Window, bool)>,
    tests: u32,
}

impl Host for Fake {
    fn open(&mut self, window: Window, minimized: bool) -> Opened {
        self.opened.push((window, minimized));
        Opened::New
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
        dispatch(UiMsg::Open(Window::Settings), &mut host),
        Flow::Continue
    ));
    assert!(matches!(
        dispatch(UiMsg::HighlightTest, &mut host),
        Flow::Continue
    ));
    assert!(matches!(
        dispatch(UiMsg::Open(Window::About), &mut host),
        Flow::Continue
    ));
    assert_eq!(
        host.opened,
        vec![(Window::Settings, false), (Window::About, false)]
    );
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

#[test]
fn opening_a_window_never_stops_the_loop_only_quit_and_a_dead_tray_do() {
    let mut host = Fake::default();
    for window in [Window::Settings, Window::About, Window::Settings] {
        assert!(matches!(
            dispatch(UiMsg::Open(window), &mut host),
            Flow::Continue
        ));
    }
    assert!(matches!(
        dispatch(UiMsg::Quit, &mut host),
        Flow::Stop(Ok(()))
    ));
}

#[test]
fn the_gui_host_opens_windows_in_the_shared_state_and_focuses_a_second_request() {
    let windows = Arc::new(Mutex::new(Windows::default()));
    let mut host = GuiHost {
        windows: Arc::clone(&windows),
    };
    assert_eq!(host.open(Window::About, true), Opened::New);
    assert_eq!(host.open(Window::About, false), Opened::Focused);
    assert!(windows.lock().unwrap().is_open(Window::About));
}

#[test]
fn without_an_egui_window_every_dialog_request_fails_with_a_warning_and_the_loop_goes_on() {
    let mut host = NoWindowsHost::new("no display");
    for window in [Window::Settings, Window::About, Window::Status] {
        assert_eq!(host.open(window, false), Opened::Failed);
        assert!(matches!(
            dispatch(UiMsg::Open(window), &mut host),
            Flow::Continue
        ));
    }
    assert!(matches!(
        dispatch(UiMsg::Quit, &mut host),
        Flow::Stop(Ok(()))
    ));
}

fn counting_callback(
    result: Result<(), String>,
) -> (HighlightTest, Arc<std::sync::atomic::AtomicU32>) {
    let calls = Arc::new(std::sync::atomic::AtomicU32::new(0));
    let seen = Arc::clone(&calls);
    let callback: HighlightTest = Arc::new(move || {
        seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        result.clone()
    });
    (callback, calls)
}

#[test]
fn the_highlight_test_calls_the_installed_callback_once() {
    let (callback, calls) = counting_callback(Ok(()));
    run_highlight_test(Some(callback)).unwrap().join().unwrap();
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_failing_or_panicking_callback_is_a_warning_and_the_loop_goes_on() {
    let (failing, calls) = counting_callback(Err("the extension is not installed".into()));
    run_highlight_test(Some(failing)).unwrap().join().unwrap();
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    let panicking: HighlightTest = Arc::new(|| panic!("boom"));
    run_highlight_test(Some(panicking)).unwrap().join().unwrap();
    // No callback installed: nothing runs and nothing stops.
    assert!(run_highlight_test(None).is_none());
    // The message handler keeps the loop going whatever the callback does.
    let mut host = Fake::default();
    assert!(matches!(
        dispatch(UiMsg::HighlightTest, &mut host),
        Flow::Continue
    ));
    assert_eq!(host.tests, 1);
}

#[test]
fn the_hosts_run_the_installed_callback_for_the_highlight_message() {
    let (callback, calls) = counting_callback(Err("unavailable".into()));
    set_highlight_test(callback);
    let mut host = NoWindowsHost::new("test");
    assert!(matches!(
        dispatch(UiMsg::HighlightTest, &mut host),
        Flow::Continue
    ));
    // The callback runs on its own thread; wait for it.
    for _ in 0..200 {
        if calls.load(std::sync::atomic::Ordering::SeqCst) > 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}
