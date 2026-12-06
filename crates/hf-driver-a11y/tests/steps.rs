//! The steps against xa11y's in-memory mock provider: no display needed.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use pmcp::RequestHandlerExtra;
use std::sync::Arc;

use hf_driver_a11y::{
    A11yDriver, ClickStepInput, CloseWindowStepInput, FocusStepInput, NodeInfo, NodeInfoStepInput,
    Target, TreeStepInput, WindowInfoStepInput, REDACTED,
};
use xa11y::{ElementData, Provider, Role};

fn provider() -> Arc<dyn Provider> {
    xa11y::mock::build_provider()
}

/// A selector that names one element of the mock tree.
fn sel(selector: &str) -> Target {
    selector.parse().unwrap()
}

const WINDOW: &str = r#"window[name="Main Window"]"#;
const BUTTON: &str = r#"[stable_id="btn-back"]"#;

#[tokio::test]
async fn a_window_and_a_node_are_described() {
    let p = provider();
    let d = A11yDriver::with_provider(Arc::clone(&p));
    let window = d
        .window_info(
            WindowInfoStepInput {
                run_cxt: None,
                window: sel(WINDOW),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(!window.window.title.is_empty(), "{window:?}");
    let button = d
        .node_info(
            NodeInfoStepInput {
                run_cxt: None,
                node: sel(BUTTON),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert_eq!(button.node.role, "button");
}

#[tokio::test]
async fn the_tree_is_nested_and_bounded() {
    let p = provider();
    let d = A11yDriver::with_provider(Arc::clone(&p));
    let tree = async |depth| {
        d.tree(
            TreeStepInput {
                run_cxt: None,
                root: sel(WINDOW),
                depth,
                nodes: None,
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap()
        .tree
        .unwrap()
    };
    let full = tree(None).await;
    assert_eq!(full.role, "window");
    assert!(!full.children.is_empty());
    assert!(tree(Some(0)).await.children.is_empty());
}

// The mock tree has no password field, so this checks what `node_info` applies to the data.
#[test]
fn a_password_value_is_never_returned() {
    let mut data = ElementData::for_role(Role::TextField);
    data.name = Some("Pin".into());
    data.value = Some("1234".into());
    data.states.password = true;
    let info = NodeInfo::of(&data);
    assert_eq!(info.value.as_deref(), Some(REDACTED));
    assert!(!format!("{info:?}").contains("1234"));
}

#[tokio::test]
async fn acts_reach_the_element() {
    let p = provider();
    let d = A11yDriver::with_provider(Arc::clone(&p));
    let focus = d
        .focus(
            FocusStepInput {
                run_cxt: None,
                target: sel(WINDOW),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(focus.dispatched);
    let click = d
        .click(
            ClickStepInput {
                run_cxt: None,
                node: sel(BUTTON),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(click.dispatched);
    // Closing is the platform's to decide; the call itself is delivered or fails honestly.
    let _ = d
        .close_window(
            CloseWindowStepInput {
                run_cxt: None,
                window: sel(WINDOW),
            },
            RequestHandlerExtra::default(),
        )
        .await;
}
