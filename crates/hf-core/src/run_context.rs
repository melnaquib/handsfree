//! [`RunContext`]: where in a plan a step is running.

use schemars::JsonSchema;
use serde::Deserialize;

/// Only set when a step runs as part of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
pub struct RunContext {
    pub driver_id: String,
    pub plan_id: String,
    pub run_id: String,
    pub step_id: String,
}
