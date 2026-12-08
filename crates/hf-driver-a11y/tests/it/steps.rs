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

#[tokio::test]
async fn the_windows_are_listed() {
    let d = A11yDriver::with_provider(provider());
    let out = d
        .list_windows(
            hf_driver_a11y::ListWindowsStepInput { run_cxt: None },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(
        out.windows.iter().any(|w| w.title == "Main Window"),
        "{out:?}"
    );
}

#[tokio::test]
async fn a_search_gives_every_match_up_to_the_limit_without_children() {
    let d = A11yDriver::with_provider(provider());
    let search = async |selector: &str, limit| {
        d.search(
            hf_driver_a11y::SearchStepInput {
                run_cxt: None,
                selector: selector.into(),
                limit,
            },
            RequestHandlerExtra::default(),
        )
        .await
    };
    // A target must match one element; a search may match many.
    let all = search("button", None).await.unwrap();
    assert!(all.total >= 1 && all.nodes.len() == all.total, "{all:?}");
    assert!(all
        .nodes
        .iter()
        .all(|n| n.role == "button" && n.children.is_empty()));
    let one = search("button", Some(1)).await.unwrap();
    assert_eq!((one.nodes.len(), one.total), (1, all.total));
    let none = search(r#"button[name="no such button"]"#, None)
        .await
        .unwrap();
    assert_eq!((none.total, none.nodes.len()), (0, 0));
    assert!(search("[[[", None).await.is_err());
}

#[tokio::test]
async fn a_launched_program_gets_the_environment_it_is_given() {
    let out = std::env::temp_dir().join(format!("hf-launch-env-{}", std::process::id()));
    let d = A11yDriver::with_provider(provider());
    let started = d
        .launch_program(
            hf_driver_a11y::LaunchProgramStepInput {
                run_cxt: None,
                program: "/bin/sh".into(),
                args: Some(vec![
                    "-c".into(),
                    format!("printf %s \"$HF_LAUNCH_TEST\" > {}", out.display()),
                ]),
                env: Some([("HF_LAUNCH_TEST".to_string(), "on".to_string())].into()),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(started.dispatched);
    for _ in 0..100 {
        if out.exists()
            && std::fs::read_to_string(&out)
                .map(|t| !t.is_empty())
                .unwrap_or(false)
        {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "on");
    let _ = std::fs::remove_file(&out);
}

#[tokio::test]
async fn a_search_for_a_role_that_does_not_exist_says_so() {
    let d = A11yDriver::with_provider(provider());
    let search = async |selector: &str| {
        d.search(
            hf_driver_a11y::SearchStepInput {
                run_cxt: None,
                selector: selector.into(),
                limit: None,
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap()
    };
    let wrong = search("text_box").await;
    assert_eq!(wrong.total, 0);
    let hint = wrong.hint.expect("a hint");
    assert!(
        hint.contains("`text_box` is not a role") && hint.contains("text_field"),
        "{hint}"
    );
    // A real role that matches nothing, and a real match, give no hint.
    assert!(search(r#"button[name="no such button"]"#)
        .await
        .hint
        .is_none());
    assert!(search("button").await.hint.is_none());
    // A target that cannot be resolved says it too.
    let err = sel("text_box").resolve(&provider()).unwrap_err();
    assert!(err.to_string().contains("is not a role"), "{err}");
}
