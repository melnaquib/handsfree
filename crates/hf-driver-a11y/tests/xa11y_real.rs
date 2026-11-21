//! Real-desktop tests. They need a running AT-SPI2 session and are `#[ignore]`d: they run only on
//! the remote test machine (`make test-ui`).
#![cfg(feature = "xa11y")]

use hf_driver_a11y::xa11y_backend::Xa11yBackend;
use hf_driver_a11y::{A11yDriver, Fields, Limits};

#[test]
#[ignore = "drives the real desktop; remote test machine only"]
fn lists_real_windows_and_reads_a_tree() {
    let d = A11yDriver::new(Xa11yBackend::new());
    let wins = d.list_windows().unwrap();
    assert!(!wins.is_empty(), "no windows visible");
    let r = d
        .list_window_nodes(
            &[wins[0].id.clone()],
            &Limits::default(),
            &Fields::compact(),
            None,
        )
        .unwrap();
    assert!(r.total_seen > 0);
}

#[test]
#[ignore = "drives the real desktop; remote test machine only"]
fn finds_nodes_with_a_selector() {
    let d = A11yDriver::new(Xa11yBackend::new());
    let r = d
        .list_nodes_str("window", &Limits::default(), &Fields::compact())
        .unwrap();
    assert!(r.total_seen > 0);
}
