//! The plan tools of the server: `plan`, `run` and `plan_and_run`. They take their arguments and
//! do nothing yet, so their fields are not read yet.
#![expect(dead_code, reason = "the tools are empty for now")]

use pmcp::server::ServerBuilder;
use pmcp::TypedTool;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

/// Input of `plan` and `plan_and_run`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct PlanInput {
    /// The id of the driver that holds the plan, such as `xa11y`.
    pub driver: String,
    /// The plan's definition.
    pub plandef: Value,
}

/// Input of `run`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct RunInput {
    /// The id of the plan to run.
    pub plan_id: String,
}

fn not_built(tool: &str) -> pmcp::Error {
    pmcp::Error::internal(format!("{tool} is not built yet"))
}

/// Adds `plan`, `run` and `plan_and_run` to the builder.
pub fn add_plan_tools(builder: ServerBuilder) -> ServerBuilder {
    builder
        .tool(
            "plan",
            TypedTool::new("plan", |_input: PlanInput, _extra| {
                Box::pin(async move { Err::<Value, _>(not_built("plan")) })
            })
            .with_description("Adds a plan to a driver. Not built yet."),
        )
        .tool(
            "run",
            TypedTool::new("run", |_input: RunInput, _extra| {
                Box::pin(async move { Err::<Value, _>(not_built("run")) })
            })
            .with_description("Starts a run of a plan. Not built yet."),
        )
        .tool(
            "plan_and_run",
            TypedTool::new("plan_and_run", |_input: PlanInput, _extra| {
                Box::pin(async move { Err::<Value, _>(not_built("plan_and_run")) })
            })
            .with_description("Adds a plan to a driver and runs it. Not built yet."),
        )
}
