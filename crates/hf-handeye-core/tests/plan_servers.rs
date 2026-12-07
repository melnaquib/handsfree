//! The planner and runner servers: tool names and schemas, and the checks that come before the
//! "not built yet" error.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use hf_handeye_core::build_handeye_server;
use pmcp::types::ToolInfo;
use pmcp::RequestHandlerExtra;
use serde_json::{json, Value};

fn info(name: &str) -> ToolInfo {
    let server = build_handeye_server().unwrap();
    server
        .get_tool(name)
        .unwrap_or_else(|| panic!("tool {name} missing"))
        .metadata()
        .unwrap_or_else(|| panic!("tool {name} has no metadata"))
}

async fn call(name: &str, args: Value) -> String {
    let server = build_handeye_server().unwrap();
    let tool = server.get_tool(name).expect("tool");
    match tool.handle(args, RequestHandlerExtra::default()).await {
        Ok(v) => panic!("expected an error, got {v}"),
        Err(e) => e.to_string(),
    }
}

fn plan() -> Value {
    json!({"id": "p", "rev": 1, "steps": [{"kind": "step", "title": "a"}]})
}

fn props(name: &str) -> Value {
    info(name).input_schema["properties"].clone()
}

fn required(name: &str) -> Vec<String> {
    info(name).input_schema["required"]
        .as_array()
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

#[test]
fn the_descriptions_come_from_the_rustdoc() {
    for (name, text) in [
        ("plan", "answers its `plan_id` and `rev`"),
        ("run", "latest rev unless `rev` is given"),
        ("run_and_plan", "answers `plan_id`, `rev` and `run_id`"),
    ] {
        let description = info(name).description.unwrap_or_default();
        // The wording differs from the old `description = ...` arguments, so this shows pmcp read the doc.
        assert!(
            description.contains(text)
                || description.contains(&text.replace("latest", "the latest")),
            "{name}: {description}"
        );
    }
}

#[test]
fn the_tools_are_listed_with_their_schemas() {
    let p = props("plan");
    assert!(p.get("driver").is_some() && p.get("plan").is_some());
    // The SequencePlan schema is in the input, inline or by reference.
    let schema = info("plan").input_schema.to_string();
    assert!(schema.contains("warn_on_fail"), "{schema}");
    assert!(schema.contains("steps"), "{schema}");
    assert_eq!(required("plan"), ["driver", "plan"]);

    let r = props("run");
    for k in ["driver", "plan_id", "rev", "waiton", "prerun"] {
        assert!(r.get(k).is_some(), "{k}");
    }
    let req = required("run");
    assert!(req.contains(&"driver".into()) && req.contains(&"plan_id".into()));
    for k in ["rev", "waiton", "prerun"] {
        assert!(!req.contains(&k.to_string()), "{k} must be optional");
    }

    let rp = props("run_and_plan");
    for k in ["driver", "plan", "waiton", "prerun"] {
        assert!(rp.get(k).is_some(), "{k}");
    }
    let req = required("run_and_plan");
    assert!(req.contains(&"driver".into()) && req.contains(&"plan".into()));
    assert!(!req.contains(&"waiton".to_string()));
    assert!(!req.contains(&"prerun".to_string()));
}

#[test]
fn the_old_name_is_gone() {
    let server = build_handeye_server().unwrap();
    assert!(server.get_tool("plan_and_run").is_none());
}

#[tokio::test]
async fn an_unknown_driver_is_an_error() {
    for (tool, args) in [
        ("plan", json!({"driver": "nope", "plan": plan()})),
        ("run", json!({"driver": "nope", "plan_id": "p"})),
        ("run_and_plan", json!({"driver": "nope", "plan": plan()})),
    ] {
        let e = call(tool, args).await;
        assert!(e.contains("unknown driver `nope`"), "{tool}: {e}");
    }
}

#[tokio::test]
async fn an_invalid_plan_names_the_problem() {
    let empty_id = json!({"id": "", "rev": 1});
    let e = call("plan", json!({"driver": "a11y", "plan": empty_id})).await;
    assert!(e.contains("`id` is empty"), "{e}");

    let mut bad = plan();
    bad["warn_on_fail"] = json!(["7"]);
    let e = call("run_and_plan", json!({"driver": "a11y", "plan": bad})).await;
    assert!(e.contains("warn_on_fail names step `7`"), "{e}");

    let mut bad = plan();
    bad["warn_on_fail"] = json!(["x"]);
    let e = call("plan", json!({"driver": "a11y", "plan": bad})).await;
    assert!(e.contains("not a step id"), "{e}");
}

#[tokio::test]
async fn valid_input_gives_the_not_built_error() {
    let mut ok = plan();
    ok["warn_on_fail"] = json!(["1"]);
    for (tool, args) in [
        ("plan", json!({"driver": "a11y", "plan": ok.clone()})),
        ("run", json!({"driver": "a11y", "plan_id": "p", "rev": 2})),
        ("run", json!({"driver": "a11y", "plan_id": "p"})),
        (
            "run_and_plan",
            json!({"driver": "a11y", "plan": ok, "waiton": "r1", "prerun": "r0"}),
        ),
    ] {
        let e = call(tool, args).await;
        assert!(
            e.contains("not built yet: running plans is not implemented"),
            "{tool}: {e}"
        );
    }
}
