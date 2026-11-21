use hf_driver_a11y::{
    A11yBackend, A11yDriver, A11yError, FakeBackend, Fields, Limits, NodeId, RawNode, WindowId,
};

fn desktop() -> (A11yDriver<FakeBackend>, String, String, String) {
    let b = FakeBackend::new();
    let w = b.add_window("Doc", "editor");
    let g = b.add_node(&w, "group", "tools");
    let ok = b.add_node(&g, "button", "OK");
    b.add_node(&g, "button", "Cancel");
    let pw = b.add_node_with(
        &w,
        RawNode {
            role: "text_field".into(),
            name: "Password".into(),
            value: Some("hunter2".into()),
            text: Some("hunter2".into()),
            password: true,
            ..RawNode::default()
        },
    );
    let w2 = b.add_window("Other", "files");
    b.add_node(&w2, "button", "OK");
    (A11yDriver::new(b), w, ok, pw)
}

#[test]
fn window_info_by_id() {
    let (d, w, _, _) = desktop();
    let wins = d.list_windows().unwrap();
    assert_eq!(wins.len(), 2);
    let infos = d.window_infos(&[wins[0].id.clone()]);
    let info = infos[0].as_ref().unwrap();
    assert_eq!((info.title.as_str(), info.app.as_str()), ("Doc", "editor"));
    assert!(info.focused && info.pid.is_some());
    assert_eq!(info.id.handle, w);
}

#[test]
fn unknown_and_stale_window_ids() {
    let (d, _, _, _) = desktop();
    let wins = d.list_windows().unwrap();
    let unknown = WindowId::new(d.generation(), "w999");
    assert!(matches!(
        d.window_infos(&[unknown])[0],
        Err(A11yError::UnknownId(_))
    ));
    let old = wins[0].id.clone();
    d.list_windows().unwrap(); // new generation
    assert!(matches!(
        d.window_infos(&[old])[0],
        Err(A11yError::StaleId { .. })
    ));
}

#[test]
fn node_info_compact_and_verbose() {
    let (d, _, ok, _) = desktop();
    d.list_windows().unwrap();
    let id = NodeId::new(d.generation(), ok);
    let compact = d.node_infos(std::slice::from_ref(&id), &Fields::compact(), false);
    let n = compact[0].as_ref().unwrap();
    assert_eq!((n.role.as_str(), n.name.as_str()), ("button", "OK"));
    let only_name = d.node_infos(
        std::slice::from_ref(&id),
        &Fields::from_list(&["name"]).unwrap(),
        false,
    );
    assert!(only_name[0].as_ref().unwrap().role.is_empty());
    let verbose = d.node_infos(&[id], &Fields::from_list(&["name"]).unwrap(), true);
    assert_eq!(verbose[0].as_ref().unwrap().role, "button");
}

#[test]
fn password_is_redacted_everywhere() {
    let (d, w, _, pw) = desktop();
    let wins = d.list_windows().unwrap();
    let id = NodeId::new(d.generation(), pw);
    let info = d.node_infos(&[id], &Fields::all(), true);
    let n = info[0].as_ref().unwrap();
    assert_eq!(n.value.as_deref(), Some("[redacted]"));
    assert!(n.text.is_none());
    let tree = d
        .list_window_nodes(
            &[wins[0].id.clone()],
            &Limits::default(),
            &Fields::all(),
            None,
        )
        .unwrap();
    // A selector must not see the secret either.
    let hit = d
        .list_nodes_str(
            "text_field[value^='hunter']",
            &Limits::default(),
            &Fields::all(),
        )
        .unwrap();
    assert!(hit.nodes.is_empty());
    let json = serde_json::to_string(&tree.nodes).unwrap();
    assert!(!json.contains("hunter2"), "{json} {w}");
}

#[test]
fn removed_node_is_an_error_not_a_panic() {
    let (d, _, ok, _) = desktop();
    d.list_windows().unwrap();
    d.backend().remove(&ok);
    let r = d.node_infos(
        &[NodeId::new(d.generation(), ok)],
        &Fields::compact(),
        false,
    );
    assert!(matches!(r[0], Err(A11yError::UnknownId(_))));
}

#[test]
fn list_window_nodes_builds_a_tree() {
    let (d, _, _, _) = desktop();
    let wins = d.list_windows().unwrap();
    let r = d
        .list_window_nodes(
            &[wins[0].id.clone()],
            &Limits::default(),
            &Fields::compact(),
            None,
        )
        .unwrap();
    assert!(!r.truncated);
    assert_eq!(r.nodes.len(), 2); // group and password field
    assert_eq!(r.nodes[0].children.len(), 2);
    assert_eq!(r.total_seen, 4);
}

#[test]
fn selector_string_and_typed_filter_agree() {
    let (d, _, _, _) = desktop();
    let fields = Fields::compact();
    let a = d
        .list_nodes_str("button[name='OK']", &Limits::default(), &fields)
        .unwrap();
    // list_nodes starts a new generation; compare handles and roles only.
    let typed = hf_driver_a11y::Selector::role("button").name_eq("OK");
    let b = d.list_nodes(&typed, &Limits::default(), &fields).unwrap();
    let key = |r: &hf_driver_a11y::ListResult| {
        r.nodes
            .iter()
            .map(|n| (n.id.handle.clone(), n.role.clone(), n.name.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(key(&a), key(&b));
    assert_eq!(a.nodes.len(), 2); // one OK in each window
}

#[test]
fn selector_forms() {
    let (d, _, _, _) = desktop();
    let l = Limits::default();
    let f = Fields::compact();
    let names = |s: &str| -> Vec<String> {
        d.list_nodes_str(s, &l, &f)
            .unwrap()
            .nodes
            .into_iter()
            .map(|n| n.name)
            .collect()
    };
    assert_eq!(names("group > button"), ["OK", "Cancel"]);
    assert_eq!(names("window button"), ["OK", "Cancel", "OK"]);
    assert_eq!(names("button:nth(2)"), ["Cancel"]);
    assert_eq!(names("group, text_field"), ["tools", "Password"]);
    assert_eq!(names("button[name^='Can']"), ["Cancel"]);
    assert_eq!(names("button[name*='K']"), ["OK", "OK"]);
    assert_eq!(names("*:nth(1)"), ["tools"]);
}

/// One node per attribute class: state, closed set, numeric, string, password.
#[test]
fn xa11y_attribute_classes_end_to_end() {
    let b = FakeBackend::new();
    let w = b.add_window("Doc", "editor");
    let node = |name: &str, states: &[&str], attrs: &[(&str, &str)]| RawNode {
        role: "check_box".into(),
        name: name.into(),
        states: states.iter().map(|s| s.to_string()).collect(),
        attrs: attrs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        ..RawNode::default()
    };
    b.add_node_with(
        &w,
        node(
            "Alpha",
            &["enabled", "focused"],
            &[("checked", "on"), ("row", "0")],
        ),
    );
    b.add_node_with(
        &w,
        node("Beta", &["enabled"], &[("checked", "off"), ("row", "2")]),
    );
    b.add_node_with(&w, node("Gamma", &[], &[("url", "https://x.test/g")]));
    b.add_node_with(
        &w,
        RawNode {
            role: "text_field".into(),
            name: "Secret".into(),
            password: true,
            ..RawNode::default()
        },
    );
    let d = A11yDriver::new(b);
    let l = Limits::default();
    let f = Fields::compact();
    let names = |s: &str| -> Vec<String> {
        d.list_nodes_str(s, &l, &f)
            .unwrap()
            .nodes
            .into_iter()
            .map(|n| n.name)
            .collect()
    };
    // State attributes (replace the old :state(x)).
    assert_eq!(names("check_box[focused=\"true\"]"), ["Alpha"]);
    assert_eq!(names("check_box[enabled=\"false\"]"), ["Gamma"]);
    // Closed set and numeric attributes.
    assert_eq!(names("[checked=\"off\"]"), ["Beta"]);
    assert_eq!(names("check_box[row=\"2\"]"), ["Beta"]);
    assert_eq!(names("check_box[row=\"002\"]"), ["Beta"]);
    // String attribute; substring operators ignore case.
    assert_eq!(names("[url^=\"HTTPS://\"]"), ["Gamma"]);
    assert_eq!(names("check_box[name*=\"ALP\"]"), ["Alpha"]);
    // The password attribute, and an attribute nobody reports matches nothing.
    assert_eq!(names("[password=\"true\"]"), ["Secret"]);
    assert!(names("[web_role=\"tab\"]").is_empty());
    // The removed pseudo-class names its position.
    let e = d
        .list_nodes_str("check_box:state(focused)", &l, &f)
        .unwrap_err();
    assert!(e.to_string().contains("[focused=\"true\"]"), "{e}");
}

#[test]
fn invalid_selector_names_the_position() {
    let (d, _, _, _) = desktop();
    let e = d
        .list_nodes_str("button[name='x", &Limits::default(), &Fields::compact())
        .unwrap_err();
    match e {
        A11yError::BadSelector(s) => assert_eq!(s.pos, 12),
        other => panic!("{other:?}"),
    }
}

#[test]
fn fields_shape_listing() {
    let (d, _, _, _) = desktop();
    let r = d
        .list_nodes_str(
            "button",
            &Limits::default(),
            &Fields::from_list(&["name"]).unwrap(),
        )
        .unwrap();
    assert!(r
        .nodes
        .iter()
        .all(|n| n.role.is_empty() && !n.name.is_empty()));
}

#[test]
fn unavailable_and_empty() {
    let d = A11yDriver::new(FakeBackend::unavailable());
    assert!(matches!(d.list_windows(), Err(A11yError::Unavailable(_))));
    assert!(matches!(
        d.list_nodes_str("button", &Limits::default(), &Fields::compact()),
        Err(A11yError::Unavailable(_))
    ));
    let empty = A11yDriver::new(FakeBackend::new());
    assert!(empty.list_windows().unwrap().is_empty());
    let r = empty
        .list_nodes_str("button", &Limits::default(), &Fields::compact())
        .unwrap();
    assert!(r.nodes.is_empty() && !r.truncated);
}

#[test]
fn reads_do_not_change_the_desktop() {
    let (d, _, _, _) = desktop();
    let before = d.backend().windows().unwrap();
    d.list_windows().unwrap();
    d.list_nodes_str("*", &Limits::default(), &Fields::all())
        .unwrap();
    assert_eq!(d.backend().windows().unwrap(), before);
    assert!(d.backend().reads() > 0);
}
