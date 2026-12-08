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
    /// Argument name to Expr; replaces that argument once evaluated (not evaluated yet: see the
    /// description of the `plan_and_run` tool).
    #[serde(default)]
    #[schemars(schema_with = "args_overrides_schema")]
    pub args_overrides: Option<BTreeMap<String, Expr>>,
}

/// The schema of `args_overrides`: a bare object. The full `Expr` schema was copied into every step
/// tool's input schema; the explanation is in the server instructions instead, once, and the value
/// is still parsed as `Expr`s.
fn args_overrides_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "description": "Argument name to Expr {scheme, kind, body}; see the description of the `plan_and_run` tool.",
        "type": ["object", "null"]
    })
}

#[cfg(test)]
#[path = "run_context_tests.rs"]
mod tests;
