//! A tagged input struct gets `run_cxt` last, optional, and still derives.
use hf_driver_macros::{step_act_input, step_read_input};
use schemars::JsonSchema;
use serde::Deserialize;

#[step_read_input]
#[derive(Deserialize, JsonSchema)]
struct ReadIn {
    a: u8,
}

#[step_act_input]
#[derive(Deserialize, JsonSchema)]
struct ActIn {}

#[test]
fn deserializes_with_and_without_run_cxt() {
    let without: ReadIn = serde_json::from_str(r#"{"a":1}"#).unwrap();
    assert_eq!(without.a, 1);
    assert!(without.run_cxt.is_none());
    let with: ReadIn = serde_json::from_str(
        r#"{"a":1,"run_cxt":{"driver_id":"d","plan_id":"p","run_id":"r","step_id":"s"}}"#,
    )
    .unwrap();
    assert_eq!(with.run_cxt.unwrap().step_id, "s");
    let act: ActIn = serde_json::from_str("{}").unwrap();
    assert!(act.run_cxt.is_none());
}

#[test]
fn the_schema_lists_run_cxt_last_and_not_required() {
    let schema = serde_json::to_value(schemars::schema_for!(ReadIn)).unwrap();
    let keys: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
    assert_eq!(keys.last().unwrap().as_str(), "run_cxt", "{keys:?}");
    let required = schema["required"].as_array().unwrap();
    assert!(!required.iter().any(|r| r == "run_cxt"));
    assert!(schema["properties"]["run_cxt"]
        .to_string()
        .contains("Only set when the step runs as part of a plan."));
}

#[test]
fn run_cxt_accepts_an_expr_map_in_args_overrides() {
    let v: ReadIn = serde_json::from_str(
        r#"{"a":1,"run_cxt":{"driver_id":"d","plan_id":"p","run_id":"r","step_id":"s",
        "args_overrides":{"a":{"scheme":"x","kind":"k","body":"b"}}}}"#,
    )
    .unwrap();
    assert_eq!(v.run_cxt.unwrap().args_overrides.unwrap().len(), 1);
}
