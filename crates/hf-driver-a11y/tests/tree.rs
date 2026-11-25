//! Bounded tree listing on xa11y's in-memory mock provider.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_driver_a11y::{A11yDriver, A11yError, Fields, Limits, NodeInfo};

fn setup() -> (A11yDriver, hf_driver_a11y::WindowId) {
    let d = A11yDriver::new(xa11y::mock::build_provider());
    let w = d.list_windows().unwrap()[0].id.clone();
    (d, w)
}

fn count(n: &NodeInfo) -> usize {
    1 + n.children.iter().map(count).sum::<usize>()
}

fn depth(n: &NodeInfo) -> usize {
    1 + n.children.iter().map(depth).max().unwrap_or(0)
}

fn kids() -> Fields {
    Fields::from_list(&["role", "name", "children"]).unwrap()
}

#[test]
fn whole_window_tree_with_the_window_as_root() {
    let (d, w) = setup();
    let r = d
        .list_window_nodes(&[w], &Limits::default(), &Fields::compact(), None)
        .unwrap();
    assert_eq!(r.nodes.len(), 1);
    assert_eq!(r.nodes[0].role, "window");
    assert_eq!(r.nodes[0].name, "Main Window");
    assert!(count(&r.nodes[0]) >= 10);
    assert!(!r.truncated && !r.clamped);
    assert_eq!(r.total_seen, count(&r.nodes[0]));
}

#[test]
fn depth_cap_truncates_and_says_so() {
    let (d, w) = setup();
    let l = Limits {
        depth: Some(1),
        nodes: None,
    };
    let r = d.list_window_nodes(&[w], &l, &kids(), None).unwrap();
    assert_eq!(depth(&r.nodes[0]), 2, "window plus one level");
    assert!(r.truncated);
}

#[test]
fn node_cap_truncates_and_says_so() {
    let (d, w) = setup();
    let l = Limits {
        depth: None,
        nodes: Some(5),
    };
    let r = d.list_window_nodes(&[w], &l, &kids(), None).unwrap();
    assert_eq!(count(&r.nodes[0]), 5);
    assert!(r.truncated);
}

#[test]
fn request_above_the_hard_caps_is_clamped() {
    let (d, w) = setup();
    let l = Limits {
        depth: Some(1000),
        nodes: Some(1_000_000),
    };
    let r = d.list_window_nodes(&[w], &l, &kids(), None).unwrap();
    assert!(r.clamped);
}

#[test]
fn fields_choose_what_is_returned() {
    let (d, w) = setup();
    let f = Fields::from_list(&["name", "children"]).unwrap();
    let r = d
        .list_window_nodes(&[w], &Limits::default(), &f, None)
        .unwrap();
    let root = &r.nodes[0];
    assert!(root.role.is_empty() && !root.name.is_empty());
    assert!(!root.children.is_empty());
    assert!(root.states.is_empty() && root.actions.is_empty());
}

#[test]
fn without_children_only_the_window_comes_back() {
    let (d, w) = setup();
    let f = Fields::from_list(&["name"]).unwrap();
    let r = d
        .list_window_nodes(&[w], &Limits::default(), &f, None)
        .unwrap();
    assert!(r.nodes[0].children.is_empty());
}

#[test]
fn compact_json_omits_empty_fields() {
    let (d, w) = setup();
    let f = Fields::from_list(&["role", "name"]).unwrap();
    let r = d
        .list_window_nodes(&[w], &Limits::default(), &f, None)
        .unwrap();
    let json = serde_json::to_string(&r.nodes[0]).unwrap();
    assert!(!json.contains("actions") && !json.contains("states") && !json.contains("bounds"));
}

#[test]
fn ids_in_the_tree_resolve() {
    let (d, w) = setup();
    let r = d
        .list_window_nodes(&[w], &Limits::default(), &kids(), None)
        .unwrap();
    let id = r.nodes[0].children[0].id.clone();
    let info = d.node_infos(&[id], &Fields::compact(), false);
    assert!(info[0].is_ok());
}

#[test]
fn a_selector_gives_a_flat_list_of_matches() {
    let (d, w) = setup();
    let r = d
        .list_window_nodes(&[w], &Limits::default(), &kids(), Some("button"))
        .unwrap();
    assert!(r.nodes.len() >= 2);
    assert!(r
        .nodes
        .iter()
        .all(|n| n.role == "button" && n.children.is_empty()));
}

#[test]
fn stale_window_id_is_refused() {
    let (d, w) = setup();
    let _ = d.list_windows().unwrap();
    let err = d
        .list_window_nodes(&[w], &Limits::default(), &kids(), None)
        .unwrap_err();
    assert!(matches!(err, A11yError::StaleId { .. }));
}
