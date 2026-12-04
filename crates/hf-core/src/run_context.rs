//! [`RunContext`]: where in a plan a step is running.

use schemars::{schema_for, JsonSchema, Schema};
use serde::Deserialize;

/// Only set when a step runs as part of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
pub struct RunContext {
    pub driver_id: String,
    pub plan_id: String,
    pub run_id: String,
    pub step_id: String,
}

/// A `#[schemars(transform = ...)]` function: adds the optional `run_cxt` property, with
/// [`RunContext`]'s schema, after the properties the args struct already has. It is not added to
/// `required`.
pub fn add_run_cxt(schema: &mut Schema) {
    let mut run_cxt = schema_for!(RunContext);
    run_cxt.remove("$schema");
    if let Some(props) = schema
        .ensure_object()
        .entry("properties")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
    {
        props.insert("run_cxt".into(), run_cxt.to_value());
    }
}
