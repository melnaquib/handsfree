//! The steps against xa11y's in-memory mock provider: no display needed.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Arc;

use hf_core::Expr;
use hf_driver::StepError;
use hf_driver_a11y::{
    A11yDriver, ClickStepInput, CloseWindowStepInput, FocusStepInput, NodeInfoStepInput, Target,
    TreeStepInput, WindowInfoStepInput, REDACTED,
};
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
    let d = A11yDriver::default();
    let window = d
        .window_info(WindowInfoStepInput {
            run_cxt: None,
            window: first(&p, "window").into(),
        })
        .unwrap();
    assert!(!window.window.title.is_empty(), "{window:?}");
    let button = d
        .node_info(NodeInfoStepInput {
            run_cxt: None,
            node: first(&p, "button").into(),
        })
        .unwrap();
    assert_eq!(button.node.role, "button");
}

#[test]
fn the_tree_is_nested_and_bounded() {
    let p = provider();
    let d = A11yDriver::default();
    let tree = |depth| {
        d.tree(TreeStepInput {
            run_cxt: None,
            root: first(&p, "window").into(),
            depth,
            nodes: None,
        })
        .unwrap()
        .tree
        .unwrap()
    };
    let full = tree(None);
    assert_eq!(full.role, "window");
    assert!(!full.children.is_empty());
    assert!(tree(Some(0)).children.is_empty());
}

#[test]
fn a_password_value_is_never_returned() {
    let p = provider();
    let mut data = ElementData::for_role(Role::TextField);
    data.name = Some("Pin".into());
    data.value = Some("1234".into());
    data.states.password = true;
    let el = Element::new(data, Arc::clone(&p));
    let info = A11yDriver::default()
        .node_info(NodeInfoStepInput {
            run_cxt: None,
            node: el.into(),
        })
        .unwrap();
    assert_eq!(info.node.value.as_deref(), Some(REDACTED));
    assert!(!format!("{info:?}").contains("1234"));
}

#[test]
fn acts_reach_the_element() {
    let p = provider();
    let d = A11yDriver::default();
    let focus = d
        .focus(FocusStepInput {
            run_cxt: None,
            target: first(&p, "window").into(),
        })
        .unwrap();
    assert!(focus.dispatched);
    let click = d
        .click(ClickStepInput {
            run_cxt: None,
            node: first(&p, "button").into(),
        })
        .unwrap();
    assert!(click.dispatched);
    // Closing is the platform's to decide; the call itself is delivered or fails honestly.
    let _ = d.close_window(CloseWindowStepInput {
        run_cxt: None,
        window: first(&p, "window").into(),
    });
}

#[test]
fn an_expression_target_is_not_resolved_here() {
    let e = A11yDriver::default()
        .click(ClickStepInput {
            run_cxt: None,
            node: Target::Expr(Expr {
                scheme: "xa11y_stable_id".into(),
                kind: "element".into(),
                body: "abc".into(),
            }),
        })
        .unwrap_err();
    assert!(matches!(e, StepError::Unsupported(_)), "{e}");
}

#[test]
fn a_target_given_as_text_is_an_expr_in_json() {
    let t: Target = r#"{"scheme":"xa11y_stable_id","kind":"element","body":"abc"}"#
        .parse()
        .unwrap();
    assert!(matches!(t, Target::Expr(e) if e.body == "abc"));
    assert!("abc".parse::<Target>().is_err());
}
