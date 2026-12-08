//! [`RunContext`]: where in a plan a step is running.

use schemars::{json_schema, JsonSchema, Schema, SchemaGenerator};
use serde::Deserialize;
use std::collections::BTreeMap;

use crate::Expr;

/// Only set when a step runs as part of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
pub struct RunContext {
    pub driver_id: String,
    pub plan_id: String,
    pub run_id: String,
    pub step_id: String,
    /// Argument name to Expr; replaces that argument once evaluated. Steps ignore it until the
    /// middleware that evaluates it exists.
    #[serde(default)]
    #[schemars(schema_with = "args_overrides_schema")]
    pub args_overrides: Option<BTreeMap<String, Expr>>,
}

/// The schema of `args_overrides`: a bare object. The full `Expr` schema is copied into every step
/// tool's input schema, and nothing reads the overrides yet, so it is left out of the schema (it is
/// still parsed).
fn args_overrides_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "description": "Not used yet: argument name to Expr {scheme, kind, body}.",
        "type": ["object", "null"]
    })
}

#[cfg(test)]
#[path = "run_context_tests.rs"]
mod tests;
