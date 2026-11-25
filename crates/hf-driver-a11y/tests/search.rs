//! Selector search on xa11y's in-memory mock provider: the driver returns exactly what xa11y
//! returns for the same selector string.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use hf_driver_a11y::{A11yDriver, A11yError, Fields, Limits, Query};
use xa11y::{Locator, Provider};

fn setup() -> (A11yDriver, Arc<dyn Provider>) {
    let p: Arc<dyn Provider> = xa11y::mock::build_provider();
    (A11yDriver::new(Arc::clone(&p)), p)
}

fn direct(p: &Arc<dyn Provider>, sel: &str) -> Vec<(String, String)> {
    Locator::new(Arc::clone(p), None, sel)
        .elements()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e.data().role.to_snake_case().to_string(),
                e.data().name.clone().unwrap_or_default(),
            )
        })
        .collect()
}

fn via_driver(d: &A11yDriver, sel: &str) -> Vec<(String, String)> {
    d.list_nodes(sel, &Limits::default(), &Fields::compact())
        .unwrap()
        .nodes
        .into_iter()
        .map(|n| (n.role, n.name))
        .collect()
}

/// Every form of the grammar with the number of nodes xa11y's mock tree yields for it. A selector
/// that matches nothing would make "driver == direct" pass vacuously, so each count is explicit.
const GRAMMAR: &[(&str, usize)] = &[
    ("button", 2),
    (r#"button[name="Back"]"#, 1),
    (r#"[name^="Ba"]"#, 1),
    (r#"[name*="ack"]"#, 1),
    (r#"[name$="k"]"#, 1),
    ("toolbar > button", 2),
    ("window button", 2),
    ("button, check_box", 3),
    ("list_item:nth(2)", 1),
    ("list > list_item:nth(1)", 1),
    (r#"text_field[editable="true"]"#, 1),
    (r#"button[enabled="false"]"#, 1),
    (r#"*[name="Search"]"#, 1),
    ("group > *", 5),
    ("list:nth(1) > list_item", 2),
    (r#"[value="hello"]"#, 1),
];

#[test]
fn same_nodes_as_xa11y_for_the_grammar() {
    let (d, p) = setup();
    for (sel, count) in GRAMMAR {
        let want = direct(&p, sel);
        assert_eq!(want.len(), *count, "{sel}: {want:?}");
        assert_eq!(via_driver(&d, sel), want, "{sel}");
    }
}

#[test]
fn nth_applies_per_segment_as_in_xa11y() {
    let (d, _) = setup();
    let names = |sel: &str| {
        via_driver(&d, sel)
            .into_iter()
            .map(|n| n.1)
            .collect::<Vec<_>>()
    };
    // `:nth` in the middle picks the first list, then all of its items. If it applied to the whole
    // chain, only "Item 1" would come back.
    assert_eq!(names("list:nth(1) > list_item"), ["Item 1", "Item 2"]);
    // `:nth` at the end picks the n-th item of each list.
    assert_eq!(names("list > list_item:nth(2)"), ["Item 2"]);
}

#[test]
fn invalid_selector_error_is_xa11ys() {
    let (d, _) = setup();
    for sel in ["button[", ":state(focused)", ""] {
        let err = d
            .list_nodes(sel, &Limits::default(), &Fields::compact())
            .unwrap_err();
        assert!(matches!(err, A11yError::Selector(_)), "{sel}: {err:?}");
    }
}

#[test]
fn text_is_not_a_selector_attribute() {
    let (d, _) = setup();
    // The mock search field has the value "hello": `value` finds it, `text` matches nothing.
    assert_eq!(via_driver(&d, r#"[value="hello"]"#).len(), 1);
    assert!(via_driver(&d, r#"[text="hello"]"#).is_empty());
}

#[test]
fn ids_come_back_usable_and_go_stale() {
    let (d, _) = setup();
    let r = d
        .list_nodes("button", &Limits::default(), &Fields::compact())
        .unwrap();
    let id = r.nodes[0].id.clone();
    let info = d.node_infos(std::slice::from_ref(&id), &Fields::compact(), true);
    assert_eq!(info[0].as_ref().unwrap().role, "button");
    let _ = d
        .list_nodes("button", &Limits::default(), &Fields::compact())
        .unwrap();
    assert!(matches!(
        d.node_infos(&[id], &Fields::compact(), false)[0],
        Err(A11yError::StaleId { .. })
    ));
}

#[test]
fn node_cap_truncates_and_says_so() {
    let (d, _) = setup();
    let l = Limits {
        depth: None,
        nodes: Some(1),
    };
    let r = d.list_nodes("*", &l, &Fields::compact()).unwrap();
    assert_eq!(r.nodes.len(), 1);
    assert!(r.truncated);
    assert!(r.total_seen > 1);
}

#[test]
fn request_above_the_hard_cap_is_clamped() {
    let (d, _) = setup();
    let l = Limits {
        depth: Some(1000),
        nodes: Some(1_000_000),
    };
    let r = d.list_nodes("button", &l, &Fields::compact()).unwrap();
    assert!(r.clamped);
    assert!(!r.truncated);
}

#[test]
fn search_inside_a_window() {
    let (d, _) = setup();
    let w = d.list_windows().unwrap()[0].id.clone();
    let r = d
        .list_window_nodes_matching(&[w], "button", &Limits::default(), &Fields::compact())
        .unwrap();
    assert!(r.nodes.len() >= 2);
}

#[test]
fn stale_window_id_is_refused() {
    let (d, _) = setup();
    let w = d.list_windows().unwrap()[0].id.clone();
    let _ = d.list_windows().unwrap();
    let err = d
        .list_window_nodes_matching(&[w], "button", &Limits::default(), &Fields::compact())
        .unwrap_err();
    assert!(matches!(err, A11yError::StaleId { .. }));
}

#[test]
fn typed_query_equals_the_hand_written_selector() {
    let (d, _) = setup();
    let q = Query::role("toolbar").child(Query::role("button").name_eq("Back"));
    let built = q.build().unwrap();
    assert_eq!(
        via_driver(&d, &built),
        via_driver(&d, r#"toolbar > button[name="Back"]"#)
    );
}

#[test]
fn reads_do_not_act_on_the_desktop() {
    let p = xa11y::mock::build_provider();
    let d = A11yDriver::new(Arc::<xa11y::mock::MockProvider>::clone(&p));
    let _ = d.list_windows().unwrap();
    let _ = d
        .list_nodes("button", &Limits::default(), &Fields::compact())
        .unwrap();
    assert!(p.actions().is_empty(), "a read performed an action");
}
