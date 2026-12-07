//! The planner and runner servers: `plan` on [`PlannerServer`], `run` and `plan_and_run` on
//! [`RunnerServer`]. A call checks its input, finds the driver by name and has it hold the plan
//! (`add_plan`) or the run (`add_run`), then asks it to do the run (`do_run`). `do_run` does
//! nothing yet, so a run is recorded but not executed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use hf_driver::{assign_ids, ErasedDriver, Plan, Run, SequencePlan, StepId};
use pmcp::{mcp_server, McpServer, RequestHandlerExtra, ServerBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The registered drivers by name, as `drivers[driver-id]`.
pub type DriverMap = Arc<BTreeMap<String, Arc<dyn ErasedDriver>>>;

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

/// The `run` part of `plan_and_run`: the same as [`RunInput`], but `driver` and `plan_id` may be
/// left out, because the plan part already says them. When given they must agree with the plan.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct RunPart {
    /// The driver; when given it must be the plan's driver.
    #[serde(default)]
    pub driver: Option<String>,
    /// The plan id; when given it must be the plan's id.
    #[serde(default)]
    pub plan_id: Option<String>,
    /// The revision; when given it must be the plan's rev.
    #[serde(default)]
    pub rev: Option<u64>,
    /// The id of a run to wait on before this one starts.
    #[serde(default)]
    pub waiton: Option<String>,
    /// The id of a run that must have been done before this one.
    #[serde(default)]
    pub prerun: Option<String>,
}

/// Input of `plan_and_run`: a `plan` and a `run`, both nested.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct PlanAndRunInput {
    /// What `plan` takes.
    pub plan: PlanInput,
    /// What `run` takes; its `driver`, `plan_id` and `rev` are optional repeats of the plan's.
    #[serde(default)]
    pub run: RunPart,
}

/// Output of `plan_and_run`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanAndRunOutput {
    /// The id of the plan.
    pub plan_id: String,
    /// The revision that was added.
    pub rev: u64,
    /// The id of the run that was added.
    pub run_id: String,
}

fn invalid(msg: impl Into<String>) -> pmcp::Error {
    pmcp::Error::validation(msg.into())
}

/// The driver with this name, or an error that lists the registered ones.
fn find_driver<'a>(
    drivers: &'a BTreeMap<String, Arc<dyn ErasedDriver>>,
    name: &str,
) -> pmcp::Result<&'a Arc<dyn ErasedDriver>> {
    drivers.get(name).ok_or_else(|| {
        let known: Vec<&str> = drivers.keys().map(String::as_str).collect();
        invalid(format!(
            "unknown driver `{name}`; registered drivers: {}",
            known.join(", ")
        ))
    })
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

fn driver_err(e: hf_driver::DriverPlanError) -> pmcp::Error {
    invalid(e.to_string())
}

/// Checks a plan, then has the driver hold it.
fn do_plan(drivers: &DriverMap, input: &PlanInput) -> pmcp::Result<PlanOutput> {
    let driver = find_driver(drivers, &input.driver)?;
    check_plan(&input.plan)?;
    driver
        .add_plan(Arc::new(input.plan.clone()))
        .map_err(driver_err)?;
    Ok(PlanOutput {
        plan_id: input.plan.id().to_string(),
        rev: input.plan.rev(),
    })
}

/// Has the driver hold a run of the plan (the latest rev unless `rev` is given), then asks it to
/// do the run.
async fn do_run(
    drivers: &DriverMap,
    driver_name: &str,
    plan_id: &str,
    rev: Option<u64>,
    waiton: Option<&str>,
    prerun: Option<&str>,
) -> pmcp::Result<RunOutput> {
    let driver = find_driver(drivers, driver_name)?;
    if plan_id.trim().is_empty() {
        return Err(invalid("`plan_id` is empty"));
    }
    if rev == Some(0) {
        return Err(invalid("`rev` must be 1 or more"));
    }
    check_run_refs(waiton, prerun)?;
    let plan = match rev {
        Some(r) => driver.get_plan_rev(plan_id, r),
        None => driver.get_plan(plan_id),
    }
    .ok_or_else(|| match rev {
        Some(r) => invalid(format!("unknown plan `{plan_id}` revision {r}")),
        None => invalid(format!("unknown plan `{plan_id}`")),
    })?;
    let mut run = Run::new(plan_id, plan.rev());
    if let Some(w) = waiton {
        run = run.with_waiton(w);
    }
    if let Some(p) = prerun {
        run = run.with_prerun(p);
    }
    let run_id = driver.add_run(run).map_err(driver_err)?;
    driver.do_run(&run_id).await.map_err(driver_err)?;
    Ok(RunOutput { run_id })
}

/// The server with the `plan` tool.
#[derive(Clone)]
pub struct PlannerServer {
    drivers: DriverMap,
}

impl PlannerServer {
    #[must_use]
    pub fn new(drivers: DriverMap) -> Self {
        Self { drivers }
    }
}

#[mcp_server]
impl PlannerServer {
    /// Adds a plan to a driver; answers its `plan_id` and `rev`.
    #[mcp_tool]
    pub async fn plan(
        &self,
        input: PlanInput,
        _extra: RequestHandlerExtra,
    ) -> pmcp::Result<PlanOutput> {
        do_plan(&self.drivers, &input)
    }
}

/// The server with the `run` and `plan_and_run` tools.
#[derive(Clone)]
pub struct RunnerServer {
    drivers: DriverMap,
}

impl RunnerServer {
    #[must_use]
    pub fn new(drivers: DriverMap) -> Self {
        Self { drivers }
    }
}

#[mcp_server]
impl RunnerServer {
    /// Adds a run of a plan the driver holds (the latest rev unless `rev` is given) and asks the driver to do it; answers its `run_id`.
    #[mcp_tool]
    pub async fn run(
        &self,
        input: RunInput,
        _extra: RequestHandlerExtra,
    ) -> pmcp::Result<RunOutput> {
        do_run(
            &self.drivers,
            &input.driver,
            &input.plan_id,
            input.rev,
            input.waiton.as_deref(),
            input.prerun.as_deref(),
        )
        .await
    }

    /// Adds a plan to a driver, then a run of it; answers `plan_id`, `rev` and `run_id`.
    #[mcp_tool]
    pub async fn plan_and_run(
        &self,
        input: PlanAndRunInput,
        _extra: RequestHandlerExtra,
    ) -> pmcp::Result<PlanAndRunOutput> {
        let driver = find_driver(&self.drivers, &input.plan.driver)?;
        check_plan(&input.plan.plan)?;
        let (plan_id, rev) = (input.plan.plan.id(), input.plan.plan.rev());
        let run = &input.run;
        // The repeated fields must agree with the plan.
        if let Some(d) = run.driver.as_deref().filter(|d| *d != input.plan.driver) {
            return Err(invalid(format!(
                "`run.driver` is `{d}` but `plan.driver` is `{}`",
                input.plan.driver
            )));
        }
        if let Some(p) = run.plan_id.as_deref().filter(|p| *p != plan_id) {
            return Err(invalid(format!(
                "`run.plan_id` is `{p}` but `plan.plan.id` is `{plan_id}`"
            )));
        }
        if let Some(r) = run.rev.filter(|r| *r != rev) {
            return Err(invalid(format!(
                "`run.rev` is {r} but `plan.plan.rev` is {rev}"
            )));
        }
        check_run_refs(run.waiton.as_deref(), run.prerun.as_deref())?;
        // Refuse an unknown prerun before the plan is added, so a bad call leaves nothing behind.
        if let Some(pre) = run.prerun.as_deref() {
            if driver.get_run(pre).is_none() {
                return Err(invalid(format!("unknown prerun run `{pre}`")));
            }
        }
        let planned = do_plan(&self.drivers, &input.plan)?;
        let ran = do_run(
            &self.drivers,
            &input.plan.driver,
            &planned.plan_id,
            Some(planned.rev),
            run.waiton.as_deref(),
            run.prerun.as_deref(),
        )
        .await?;
        Ok(PlanAndRunOutput {
            plan_id: planned.plan_id,
            rev: planned.rev,
            run_id: ran.run_id,
        })
    }
}

/// Adds the planner and runner servers to the builder; they find drivers in `drivers`.
pub fn add_plan_tools(builder: ServerBuilder, drivers: &DriverMap) -> ServerBuilder {
    let builder = PlannerServer::new(Arc::clone(drivers)).register(builder);
    RunnerServer::new(Arc::clone(drivers)).register(builder)
}
