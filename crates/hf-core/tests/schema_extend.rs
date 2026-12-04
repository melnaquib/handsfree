//! How `run_cxt` gets into an args struct's schema: `transform` adds the property, `extend` adds
//! fixed top-level keys (it replaces a whole key, so it cannot add one property).

use hf_core::{add_run_cxt, RunContext};
use schemars::{schema_for, JsonSchema};
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
#[schemars(extend("x-step" = {"read_only": true}), transform = add_run_cxt)]
#[allow(dead_code)] // only its schema is looked at
struct Args {
    x: u8,
    y: String,
}

#[test]
fn run_cxt_is_last_and_optional() {
    let schema = schema_for!(Args).to_value();
    println!("{}", serde_json::to_string_pretty(&schema).unwrap());
    let keys: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["x", "y", "run_cxt"]);
    assert_eq!(schema["required"], serde_json::json!(["x", "y"]));
    assert_eq!(schema["x-step"]["read_only"], true);
    assert!(schema["properties"]["run_cxt"]["properties"]["step_id"].is_object());
}

#[test]
fn run_cxt_value_parses() {
    let _: RunContext = serde_json::from_value(serde_json::json!({
        "driver_id": "a11y", "plan_id": "p", "run_id": "r", "step_id": "s"
    }))
    .unwrap();
}
