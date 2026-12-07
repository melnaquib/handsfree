//! `focus` and `close_window` try the window manager first and fall back to accessibility.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::{Arc, Mutex};

use hf_driver_a11y::{
    A11yDriver, CloseWindowStepInput, FocusStepInput, WindowError, WindowManager,
};
use pmcp::RequestHandlerExtra;

const WINDOW: &str = r#"window[name="Main Window"]"#;

/// Records what it is asked and answers as told.
#[derive(Debug, Default)]
struct Fake {
    calls: Mutex<Vec<String>>,
    fail: bool,
}

impl WindowManager for Fake {
    fn activate(&self, pid: Option<u32>, title: &str) -> Result<String, WindowError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("activate {pid:?} {title}"));
        if self.fail {
            Err(WindowError("2 windows match".into()))
        } else {
            Ok("activated".into())
        }
    }

    fn close(&self, pid: Option<u32>, title: &str) -> Result<String, WindowError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("close {pid:?} {title}"));
        if self.fail {
            Err(WindowError("no window matches".into()))
        } else {
            Ok("asked".into())
        }
    }
}

fn driver(fake: &Arc<Fake>) -> A11yDriver {
    A11yDriver::with_provider(xa11y::mock::build_provider()).with_window_manager(fake.clone())
}

async fn focus(d: &A11yDriver) -> String {
    d.focus(
        FocusStepInput {
            run_cxt: None,
            target: WINDOW.parse().unwrap(),
        },
        RequestHandlerExtra::default(),
    )
    .await
    .unwrap()
    .via
}

async fn close(d: &A11yDriver) -> String {
    d.close_window(
        CloseWindowStepInput {
            run_cxt: None,
            window: WINDOW.parse().unwrap(),
        },
        RequestHandlerExtra::default(),
    )
    .await
    .unwrap()
    .via
}

#[tokio::test]
async fn the_window_manager_is_tried_first_with_the_windows_title() {
    let fake = Arc::new(Fake::default());
    let d = driver(&fake);
    assert_eq!(focus(&d).await, "window_manager");
    assert_eq!(close(&d).await, "window_manager");
    let calls = fake.calls.lock().unwrap();
    assert!(
        calls[0].starts_with("activate") && calls[0].ends_with("Main Window"),
        "{calls:?}"
    );
    assert!(
        calls[1].starts_with("close") && calls[1].ends_with("Main Window"),
        "{calls:?}"
    );
}

#[tokio::test]
async fn when_the_window_manager_fails_accessibility_does_it() {
    let fake = Arc::new(Fake {
        fail: true,
        ..Fake::default()
    });
    let d = driver(&fake);
    assert_eq!(focus(&d).await, "accessibility");
    assert_eq!(close(&d).await, "accessibility");
    assert_eq!(fake.calls.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_driver_over_a_given_provider_has_no_window_manager_of_its_own() {
    let d = A11yDriver::with_provider(xa11y::mock::build_provider());
    assert_eq!(focus(&d).await, "accessibility");
}
