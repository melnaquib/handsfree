//! The steps against xa11y's in-memory mock provider: no display needed.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Arc;

use hf_driver::{Driver, Expr, OpError};
use hf_driver_a11y::{
    click, close_window, focus, node_info, tree, window_info, A11yDriver, Target, REDACTED,
};
use serde_json::{json, Value};
use xa11y::{Element, ElementData, Locator, Provider, Role};

fn provider() -> Arc<dyn Provider> {
    xa11y::mock::build_provider()
}

fn first(p: &Arc<dyn Provider>, selector: &str) -> Element {
    Locator::new(Arc::clone(p), None, selector)
        .elements()
        .unwrap()
        .remove(0)
}

#[test]
fn a_window_and_a_node_are_described() {
    let p = provider();
    let window = window_info(first(&p, "window").into()).unwrap();
    assert!(window["title"].is_string(), "{window}");
    let button = node_info(first(&p, "button").into()).unwrap();
    assert_eq!(button["role"], "button");
}

#[test]
fn the_tree_is_nested_and_bounded() {
    let p = provider();
    let full = tree(first(&p, "window").into(), None, None).unwrap();
    assert_eq!(full["role"], "window");
    assert!(full["children"].as_array().is_some_and(|c| !c.is_empty()));
    let shallow = tree(first(&p, "window").into(), Some(0), None).unwrap();
    assert!(shallow.get("children").is_none(), "{shallow}");
}

#[test]
fn a_password_value_is_never_returned() {
    let p = provider();
    let mut data = ElementData::for_role(Role::TextField);
    data.name = Some("Pin".into());
    data.value = Some("1234".into());
    data.states.password = true;
    let el = Element::new(data, Arc::clone(&p));
    let info = node_info(el.into()).unwrap();
    assert_eq!(info["value"], REDACTED);
    assert!(!info.to_string().contains("1234"));
}

#[test]
fn acts_reach_the_element() {
    let p = provider();
    let ok = |v: Value| assert_eq!(v["dispatched"], true, "{v}");
    ok(focus(first(&p, "window").into()).unwrap());
    ok(click(first(&p, "button").into()).unwrap());
    // Closing is the platform's to decide; the call itself is delivered or fails honestly.
    let _ = close_window(first(&p, "window").into());
}

#[test]
fn an_expression_target_is_not_resolved_here() {
    let e = click(Target::Expr(Expr::new("abc"))).unwrap_err();
    assert!(matches!(e, OpError::Unsupported(_)), "{e}");
}

#[test]
fn the_registered_steps_take_the_target_as_text() {
    let driver = A11yDriver;
    let ctx = driver.start_run();
    let (_, op) = driver.ops().find("click").unwrap();
    let e = op(Some("abc"), json!(null), Some(&ctx)).unwrap_err();
    assert!(matches!(e, OpError::Unsupported(_)), "{e}");
    let e = op(None, json!(null), Some(&ctx)).unwrap_err();
    assert!(matches!(e, OpError::MissingTarget), "{e}");
}
