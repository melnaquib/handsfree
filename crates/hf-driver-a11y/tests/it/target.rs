//! A `Target` is an xa11y selector string, resolved over xa11y's in-memory mock tree.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use pmcp::RequestHandlerExtra;
use std::sync::Arc;

use hf_driver::{parse_args, StepError};
use hf_driver_a11y::{A11yDriver, NodeInfoStepInput, Target};
use schemars::schema_for;
use xa11y::Provider;

fn provider() -> Arc<dyn Provider> {
    xa11y::mock::build_provider()
}

fn target(selector: &str) -> Target {
    selector.parse().unwrap()
}

#[test]
fn a_stable_id_selector_finds_the_element() {
    let el = target(r#"[stable_id="btn-back"]"#)
        .resolve(&provider())
        .unwrap();
    assert_eq!(el.data().name.as_deref(), Some("Back"));
}

#[test]
fn a_role_and_name_selector_finds_the_element() {
    let el = target(r#"window[name="Main Window"]"#)
        .resolve(&provider())
        .unwrap();
    assert_eq!(el.data().name.as_deref(), Some("Main Window"));
}

#[test]
fn a_selector_that_matches_nothing_is_a_clear_error() {
    let e = target(r#"[stable_id="nope"]"#)
        .resolve(&provider())
        .unwrap_err();
    assert!(
        matches!(&e, StepError::BadTarget(m) if m.contains("matches nothing")),
        "{e}"
    );
}

#[test]
fn a_selector_that_matches_several_is_an_error_not_a_first_match() {
    let e = target("button").resolve(&provider()).unwrap_err();
    assert!(
        matches!(&e, StepError::BadTarget(m) if m.contains("matches 2")),
        "{e}"
    );
}

#[test]
fn a_malformed_selector_is_a_bad_target() {
    let e = target("[[[").resolve(&provider()).unwrap_err();
    assert!(matches!(e, StepError::BadTarget(_)), "{e}");
}

#[test]
fn a_target_is_a_json_string_and_its_schema_is_a_string() {
    let t: Target = serde_json::from_str(r#""[stable_id=\"btn-back\"]""#).unwrap();
    assert_eq!(t.to_string(), r#"[stable_id="btn-back"]"#);
    let schema = serde_json::to_value(schema_for!(Target)).unwrap();
    assert_eq!(schema["type"], "string", "{schema}");
    assert!(schema["description"]
        .as_str()
        .unwrap()
        .contains("xa11y selector"));
}

#[test]
fn an_expr_object_is_an_invalid_argument() {
    let args = serde_json::json!({
        "node": {"scheme": "xa11y_stable_id", "kind": "element", "body": "abc"}
    });
    let e = parse_args::<NodeInfoStepInput>(args).unwrap_err();
    assert!(matches!(e, StepError::BadArgs(_)), "{e}");
}

#[tokio::test]
async fn a_step_resolves_its_target_through_the_drivers_provider() {
    let d = A11yDriver::with_provider(provider());
    let out = d
        .node_info(
            NodeInfoStepInput {
                run_cxt: None,
                node: target(r#"[stable_id="btn-back"]"#),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert_eq!(out.node.role, "button");
    let e = d
        .node_info(
            NodeInfoStepInput {
                run_cxt: None,
                node: target("button"),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, StepError::BadTarget(_)), "{e}");
}
