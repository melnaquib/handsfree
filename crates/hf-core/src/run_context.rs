//! [`RunContext`]: where in a plan a step is running.

use schemars::JsonSchema;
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
    pub args_overrides: Option<BTreeMap<String, Expr>>,
}

#[cfg(test)]
#[path = "run_context_tests.rs"]
mod tests;
