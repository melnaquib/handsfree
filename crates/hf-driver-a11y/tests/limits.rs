use hf_driver_a11y::{A11yDriver, Caps, FakeBackend, Fields, Limits};

/// A chain `depth` deep, and `width` leaves under the first node.
fn big(width: usize, depth: usize) -> (A11yDriver<FakeBackend>, String) {
    let b = FakeBackend::new();
    let w = b.add_window("Big", "app");
    let top = b.add_node(&w, "group", "top");
    for i in 0..width {
        b.add_node(&top, "button", &format!("b{i}"));
    }
    let mut parent = top;
    for i in 0..depth {
        parent = b.add_node(&parent, "group", &format!("d{i}"));
    }
    (A11yDriver::new(b), w)
}

fn count(n: &hf_driver_a11y::NodeInfo) -> usize {
    1 + n.children.iter().map(count).sum::<usize>()
}

#[test]
fn node_cap_truncates_and_says_so() {
    let (d, _) = big(100, 0);
    let wins = d.list_windows().unwrap();
    let l = Limits {
        depth: None,
        nodes: Some(10),
    };
    let r = d
        .list_window_nodes(&[wins[0].id.clone()], &l, &Fields::compact(), None)
        .unwrap();
    assert!(r.truncated);
    assert_eq!(r.nodes.iter().map(count).sum::<usize>(), 10);
}

#[test]
fn depth_cap_truncates() {
    let (d, _) = big(0, 20);
    let wins = d.list_windows().unwrap();
    let l = Limits {
        depth: Some(3),
        nodes: None,
    };
    let r = d
        .list_window_nodes(&[wins[0].id.clone()], &l, &Fields::compact(), None)
        .unwrap();
    assert!(r.truncated);
    assert_eq!(r.nodes.iter().map(count).sum::<usize>(), 3);
}

#[test]
fn complete_listing_is_not_truncated() {
    let (d, _) = big(5, 0);
    let wins = d.list_windows().unwrap();
    let r = d
        .list_window_nodes(
            &[wins[0].id.clone()],
            &Limits::default(),
            &Fields::compact(),
            None,
        )
        .unwrap();
    assert!(!r.truncated && !r.clamped);
}

#[test]
fn requests_above_hard_caps_are_clamped_and_reported() {
    let (d, _) = big(Caps::MAX_NODES + 200, 0);
    let wins = d.list_windows().unwrap();
    let l = Limits {
        depth: Some(1000),
        nodes: Some(1_000_000),
    };
    let r = d
        .list_window_nodes(&[wins[0].id.clone()], &l, &Fields::compact(), None)
        .unwrap();
    assert!(r.clamped && r.truncated);
    assert_eq!(r.nodes.iter().map(count).sum::<usize>(), Caps::MAX_NODES);
}

#[test]
fn byte_cap_truncates() {
    let b = FakeBackend::new();
    let w = b.add_window("Fat", "app");
    let big_name = "x".repeat(10_000);
    for _ in 0..100 {
        b.add_node(&w, "label", &big_name);
    }
    let d = A11yDriver::new(b);
    let wins = d.list_windows().unwrap();
    let l = Limits {
        depth: None,
        nodes: Some(5000),
    };
    let r = d
        .list_window_nodes(&[wins[0].id.clone()], &l, &Fields::compact(), None)
        .unwrap();
    assert!(r.truncated);
    let bytes = serde_json::to_vec(&r.nodes).unwrap().len();
    assert!(bytes <= Caps::MAX_BYTES + 100);
    assert!(r.nodes.len() < 100);
}

#[test]
fn filter_results_are_capped_by_node_limit() {
    let (d, _) = big(100, 0);
    let l = Limits {
        depth: None,
        nodes: Some(7),
    };
    let r = d.list_nodes_str("button", &l, &Fields::compact()).unwrap();
    assert!(r.truncated);
    assert_eq!(r.nodes.len(), 7);
}

#[test]
fn ids_from_old_generation_are_rejected_for_window_listing() {
    let (d, _) = big(3, 0);
    let wins = d.list_windows().unwrap();
    d.list_windows().unwrap();
    let r = d.list_window_nodes(
        &[wins[0].id.clone()],
        &Limits::default(),
        &Fields::compact(),
        None,
    );
    assert!(matches!(r, Err(hf_driver_a11y::A11yError::StaleId { .. })));
}
