//! Window listing and info on xa11y's in-memory mock provider (no display needed).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_driver_a11y::{A11yDriver, A11yError, WindowId};

fn driver() -> A11yDriver {
    A11yDriver::new(xa11y::mock::build_provider())
}

#[test]
fn lists_the_mock_window() {
    let d = driver();
    let wins = d.list_windows().unwrap();
    assert_eq!(wins.len(), 1);
    assert_eq!(wins[0].title, "Main Window");
    assert_eq!(wins[0].app, "TestApp");
    assert!(wins[0].focused);
    assert_eq!(wins[0].id.generation, d.generation());
}

#[test]
fn info_by_id_matches_the_listing() {
    let d = driver();
    let wins = d.list_windows().unwrap();
    let info = d.window_infos(&[wins[0].id.clone()]);
    assert_eq!(info.len(), 1);
    assert_eq!(info[0].as_ref().unwrap(), &wins[0]);
}

#[test]
fn stale_after_a_new_listing() {
    let d = driver();
    let old = d.list_windows().unwrap()[0].id.clone();
    let _new = d.list_windows().unwrap();
    match &d.window_infos(&[old])[0] {
        Err(A11yError::StaleId {
            generation,
            current,
            ..
        }) => assert!(generation < current),
        other => panic!("expected stale id, got {other:?}"),
    }
}

#[test]
fn unknown_handle_is_an_error() {
    let d = driver();
    let g = d.list_windows().unwrap()[0].id.generation;
    let bogus = WindowId::new(g, "w999");
    assert!(matches!(
        d.window_infos(&[bogus])[0],
        Err(A11yError::UnknownId(_))
    ));
}

#[test]
fn many_ids_give_one_result_each() {
    let d = driver();
    let w = d.list_windows().unwrap()[0].id.clone();
    let r = d.window_infos(&[w.clone(), WindowId::new(w.generation, "w999"), w]);
    assert_eq!(r.len(), 3);
    assert!(r[0].is_ok() && r[1].is_err() && r[2].is_ok());
}
