//! Real-desktop tests, read only: they list and search but never click, type or focus. They need a
//! running AT-SPI2 session and a display (`export DISPLAY=:0`), so they are `#[ignore]`d and run
//! by hand or on the remote test machine:
//! `DISPLAY=:0 cargo test -p hf-driver-a11y --test desktop_read -- --ignored`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_driver_a11y::{A11yDriver, Fields, Limits};

fn driver() -> A11yDriver {
    A11yDriver::system().expect("no accessibility service (is DISPLAY set and AT-SPI running?)")
}

#[test]
#[ignore = "drives the real desktop; remote test machine only"]
fn lists_real_windows() {
    let d = driver();
    let wins = d.list_windows().unwrap();
    // A desktop where apps do not expose accessibility (common on GNOME Wayland until the
    // toolkit-accessibility setting is on) has no top-level windows here: that is a valid answer.
    println!("top-level windows exposed: {}", wins.len());
    for w in &wins {
        println!(
            "window {} {:?} app={:?} pid={:?}",
            w.id, w.title, w.app, w.pid
        );
    }
}

#[test]
#[ignore = "drives the real desktop; remote test machine only"]
fn reads_a_real_window_tree() {
    let d = driver();
    let wins = d.list_windows().unwrap();
    let Some(first) = wins.first() else {
        println!("SKIPPED: no top-level window is exposed through accessibility on this desktop");
        return;
    };
    let w = first.id.clone();
    let l = Limits {
        depth: Some(3),
        nodes: Some(200),
    };
    let r = d
        .list_window_nodes(&[w], &l, &Fields::compact(), None)
        .unwrap();
    assert!(r.total_seen > 0);
    println!("tree nodes seen {} truncated {}", r.total_seen, r.truncated);
}

#[test]
#[ignore = "drives the real desktop; remote test machine only"]
fn searches_the_real_desktop_with_a_selector() {
    let d = driver();
    let r = d
        .list_nodes("window", &Limits::default(), &Fields::compact())
        .unwrap();
    assert!(!r.nodes.is_empty());
    let r = d
        .list_nodes("button", &Limits::default(), &Fields::compact())
        .unwrap();
    println!("buttons {} truncated {}", r.nodes.len(), r.truncated);
}

#[test]
#[ignore = "drives the real desktop; remote test machine only"]
fn an_invalid_selector_is_xa11ys_error() {
    let d = driver();
    let err = d
        .list_nodes(":state(focused)", &Limits::default(), &Fields::compact())
        .unwrap_err();
    assert!(matches!(err, hf_driver_a11y::A11yError::Selector(_)));
}
