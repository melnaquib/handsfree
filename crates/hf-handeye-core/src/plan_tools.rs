//! The planner and runner servers: `plan` on [`PlannerServer`], `run` and `run_and_plan` on
//! [`RunnerServer`]. Shell only: every call checks its input and then fails with "not built yet".
//! Nothing is registered with a driver and nothing runs.

use std::collections::BTreeSet;

use hf_driver::{assign_ids, Plan, SequencePlan, StepId};
use pmcp::{mcp_server, McpServer, RequestHandlerExtra, ServerBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What every call that passes its checks answers with.
const NOT_BUILT: &str = "not built yet: running plans is not implemented";

/// Input of `plan`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct PlanInput {
    /// The name of the driver that will hold the plan, such as `a11y`.
    pub driver: String,
    /// The plan document.
    pub plan: SequencePlan,
}

/// Output of `plan`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanOutput {
    /// The id of the plan.
    pub plan_id: String,
    /// The revision that was added.
    pub rev: u64,
}

/// Input of `run`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct RunInput {
    /// The name of the driver that holds the plan.
    pub driver: String,
    /// The id of the plan to run.
    pub plan_id: String,
    /// The revision to run; the latest when left out.
    #[serde(default)]
    pub rev: Option<u64>,
    /// The id of a run to wait on before this one starts.
    #[serde(default)]
    pub waiton: Option<String>,
    /// The id of a run that must have been done before this one.
    #[serde(default)]
    pub prerun: Option<String>,
}

/// Output of `run`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RunOutput {
    /// The id of the run that started.
    pub run_id: String,
}

/// Input of `run_and_plan`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct RunAndPlanInput {
    /// The name of the driver that will hold and run the plan.
    pub driver: String,
    /// The plan document.
    pub plan: SequencePlan,
    /// The id of a run to wait on before this one starts.
    #[serde(default)]
    pub waiton: Option<String>,
    /// The id of a run that must have been done before this one.
    #[serde(default)]
    pub prerun: Option<String>,
}

/// Output of `run_and_plan`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RunAndPlanOutput {
    /// The id of the plan.
    pub plan_id: String,
    /// The revision that was added.
    pub rev: u64,
    /// The id of the run that started.
    pub run_id: String,
}

fn invalid(msg: impl Into<String>) -> pmcp::Error {
    pmcp::Error::validation(msg.into())
}

/// Errors when no registered driver has this name.
fn check_driver(name: &str) -> pmcp::Result<()> {
    if hf_driver::drivers().any(|d| d.name == name) {
        return Ok(());
    }
    let known: Vec<&str> = hf_driver::drivers().map(|d| d.name).collect();
    Err(invalid(format!(
        "unknown driver `{name}`; registered drivers: {}",
        known.join(", ")
    )))
}

/// Checks a plan: a plan id, and `warn_on_fail` ids that parse and exist in the tree.
fn check_plan(plan: &SequencePlan) -> pmcp::Result<()> {
    if plan.id().trim().is_empty() {
        return Err(invalid("invalid plan: `id` is empty"));
    }
    let ids: BTreeSet<String> = assign_ids(plan.steps())
        .into_iter()
        .map(|(id, _)| id.to_string())
        .collect();
    // The plan keeps its `warn_on_fail` set private; its JSON form has it.
    let doc = serde_json::to_value(plan).map_err(|e| invalid(format!("invalid plan: {e}")))?;
    let warn: Vec<&str> = doc
        .get("warn_on_fail")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    for w in warn {
        if let Err(e) = w.parse::<StepId>() {
            return Err(invalid(format!(
                "invalid plan: warn_on_fail id `{w}` is not a step id: {e}"
            )));
        }
        if !ids.contains(w) {
            return Err(invalid(format!(
                "invalid plan: warn_on_fail names step `{w}`, which is not in the plan"
            )));
        }
    }
    Ok(())
}

/// A `waiton` or `prerun` run id, when given, must not be empty.
fn check_run_refs(waiton: Option<&str>, prerun: Option<&str>) -> pmcp::Result<()> {
    for (name, v) in [("waiton", waiton), ("prerun", prerun)] {
        if v.is_some_and(|v| v.trim().is_empty()) {
            return Err(invalid(format!("`{name}` is empty")));
        }
    }
    Ok(())
}

fn not_built() -> pmcp::Error {
    pmcp::Error::internal(NOT_BUILT)
}

/// The server with the `plan` tool.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlannerServer;

#[mcp_server]
impl PlannerServer {
    /// Adds a plan to a driver and gives its id and revision. Not built yet.
    #[mcp_tool(
        description = "Adds a plan to a driver; answers its plan_id and rev. Not built yet."
    )]
    pub async fn plan(
        &self,
        input: PlanInput,
        _extra: RequestHandlerExtra,
    ) -> pmcp::Result<PlanOutput> {
        check_driver(&input.driver)?;
        check_plan(&input.plan)?;
        Err(not_built())
    }
}

/// The server with the `run` and `run_and_plan` tools.
#[derive(Debug, Default, Clone, Copy)]
pub struct RunnerServer;

#[mcp_server]
impl RunnerServer {
    /// Starts a run of a plan the driver holds. Not built yet.
    #[mcp_tool(
        description = "Starts a run of a plan the driver holds (latest rev unless rev is given); answers its run_id. Not built yet."
    )]
    pub async fn run(
        &self,
        input: RunInput,
        _extra: RequestHandlerExtra,
    ) -> pmcp::Result<RunOutput> {
        check_driver(&input.driver)?;
        if input.plan_id.trim().is_empty() {
            return Err(invalid("`plan_id` is empty"));
        }
        if input.rev == Some(0) {
            return Err(invalid("`rev` must be 1 or more"));
        }
        check_run_refs(input.waiton.as_deref(), input.prerun.as_deref())?;
        Err(not_built())
    }

    /// Adds a plan to a driver and starts a run of it. Not built yet.
    #[mcp_tool(
        description = "Adds a plan to a driver and starts a run of it; answers plan_id, rev and run_id. Not built yet."
    )]
    pub async fn run_and_plan(
        &self,
        input: RunAndPlanInput,
        _extra: RequestHandlerExtra,
    ) -> pmcp::Result<RunAndPlanOutput> {
        check_driver(&input.driver)?;
        check_plan(&input.plan)?;
        check_run_refs(input.waiton.as_deref(), input.prerun.as_deref())?;
        Err(not_built())
    }
}

/// Adds the planner and runner servers to the builder.
pub fn add_plan_tools(builder: ServerBuilder) -> ServerBuilder {
    let builder = PlannerServer.register(builder);
    RunnerServer.register(builder)
}
