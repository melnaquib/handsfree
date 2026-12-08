//! The planner and runner servers: `plan` on [`PlannerServer`], `run` and `plan_and_run` on
//! [`RunnerServer`]. A call checks its input, finds the driver by name and has it hold the plan
//! (`add_plan`) or the run (`add_run`), then asks it to do the run (`do_run`) and tells the client,
//! as progress, how many steps the run has finished each time one does.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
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

/// Input of `run` (the tool is disabled for now; the type is kept for when it comes back).
#[allow(dead_code)]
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
    /// The id the run gets, if you want to choose it (otherwise the driver makes one, and you
    /// learn it only when the run is over). Choose it to send the step tools' calls, which need
    /// the run's id in their `run_cxt`, in the same turn as this call. A used id is an error.
    #[serde(default)]
    pub run_id: Option<String>,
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
    /// The id the run gets, if you want to choose it (otherwise the driver makes one, and you
    /// learn it only when the run is over). Choose it to send the step tools' calls, which need
    /// the run's id in their `run_cxt`, in the same turn as this call. A used id is an error.
    #[serde(default)]
    pub run_id: Option<String>,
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
/// The driver a tool call names: by its registered name (`a11y`) or by its id (`xa11y`, what a
/// `run_cxt` calls it), so a model that mixes the two still gets its driver.
fn find_driver<'a>(
    drivers: &'a BTreeMap<String, Arc<dyn ErasedDriver>>,
    name: &str,
) -> pmcp::Result<&'a Arc<dyn ErasedDriver>> {
    drivers
        .get(name)
        .or_else(|| {
            drivers
                .values()
                .find(|d| !name.is_empty() && d.driver_id() == name)
        })
        .ok_or_else(|| {
            let known: Vec<String> = drivers
                .iter()
                .map(|(n, d)| format!("{n} (id {})", d.driver_id()))
                .collect();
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
    // Every step is a tool call, and a step that names its id names the one its position gives.
    for (id, spec) in assign_ids(plan.steps()) {
        if spec.method.as_deref().is_none_or(|m| m.trim().is_empty()) {
            return Err(invalid(format!(
                "invalid plan: step {id} has no `method`: every step is a call of a tool"
            )));
        }
        if let Some(said) = spec.id.as_ref().filter(|said| **said != id) {
            return Err(invalid(format!(
                "invalid plan: the step at position {id} says its id is {said}"
            )));
        }
    }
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
        .add_plan(Arc::new(input.plan.clone().with_ids()))
        .map_err(driver_err)?;
    Ok(PlanOutput {
        plan_id: input.plan.id().to_string(),
        rev: input.plan.rev(),
    })
}

/// How many steps of the run are over: completed or skipped.
fn finished(run: &Run) -> usize {
    run.completed().len() + run.skipped().len()
}

/// Waits for `doing` and, each time the run finishes another step, tells the client how many
/// steps are over (`notifications/progress`, if the call carries a progress token; otherwise the
/// reports go nowhere). The total is not known: a plan can have loops and branches.
async fn with_progress<F: Future>(run: &Run, extra: &RequestHandlerExtra, doing: F) -> F::Output {
    let mut doing = std::pin::pin!(doing);
    let mut told = 0;
    loop {
        tokio::select! {
            out = &mut doing => return out,
            () = run.wait_until(|r| finished(r) > told) => {
                told = finished(run);
                // A client that stopped listening does not stop the run.
                let _ = extra
                    .report_progress(told as f64, None, Some(format!("{told} steps done")))
                    .await;
            }
        }
    }
}

/// The optional members that say how a run starts: what it waits on, what it follows, its id.
#[derive(Debug, Default, Clone, Copy)]
struct RunRefs<'a> {
    waiton: Option<&'a str>,
    prerun: Option<&'a str>,
    run_id: Option<&'a str>,
}

/// Has the driver hold a run of the plan (the latest rev unless `rev` is given), then asks it to
/// do the run.
async fn do_run(
    drivers: &DriverMap,
    driver_name: &str,
    plan_id: &str,
    rev: Option<u64>,
    refs: RunRefs<'_>,
    extra: &RequestHandlerExtra,
) -> pmcp::Result<RunOutput> {
    let RunRefs {
        waiton,
        prerun,
        run_id,
    } = refs;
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
    if let Some(id) = run_id {
        run = run.with_id(id);
    }
    let run_id = driver.add_run(run).map_err(driver_err)?;
    let state = driver
        .get_run(&run_id)
        .ok_or_else(|| invalid(format!("unknown run `{run_id}`")))?;
    with_progress(&state, extra, driver.do_run(&run_id))
        .await
        .map_err(driver_err)?;
    Ok(RunOutput { run_id })
}

// DISABLED while handsfree is developed: plans are one-shot, sent with `plan_and_run`, never stored
// and reused by id, so the `plan` tool is not registered.
// /// The server with the `plan` tool.
// #[derive(Clone)]
// pub struct PlannerServer {
//     drivers: DriverMap,
// }
//
// impl PlannerServer {
//     #[must_use]
//     pub fn new(drivers: DriverMap) -> Self {
//         Self { drivers }
//     }
// }
//
// #[mcp_server]
// impl PlannerServer {
//     /// Adds a plan to a driver; answers its `plan_id` and `rev`.
//     #[mcp_tool]
//     pub async fn plan(
//         &self,
//         input: PlanInput,
//         _extra: RequestHandlerExtra,
//     ) -> pmcp::Result<PlanOutput> {
//         do_plan(&self.drivers, &input)
//     }
// }

/// The server with the `plan_and_run` tool.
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
    // DISABLED while handsfree is developed (see `PlannerServer` above): a run of a stored plan
    // by id is not offered, only `plan_and_run`.
    // /// Adds a run of a plan the driver holds (the latest rev unless `rev` is given) and asks the driver to do it; answers its `run_id`.
    // #[mcp_tool]
    // pub async fn run(
    // &self,
    // input: RunInput,
    // extra: RequestHandlerExtra,
    // ) -> pmcp::Result<RunOutput> {
    // do_run(
    // &self.drivers,
    // &input.driver,
    // &input.plan_id,
    // input.rev,
    // RunRefs {
    // waiton: input.waiton.as_deref(),
    // prerun: input.prerun.as_deref(),
    // run_id: input.run_id.as_deref(),
    // },
    // &extra,
    // )
    // .await
    // }

    // The doc below is the text of `instructions.md` (a test checks they are the same).
    /// # handsfree: how to use this server
    ///
    /// handsfree lets you look at and act on the user's desktop through its accessibility tree. The tools
    /// are named after their driver: `a11y_*` are the accessibility driver's steps. Steps that only look
    /// (`read`) change nothing; steps that act (`act`) can change the desktop, so use them with care and
    /// ask the user when the step is risky.
    ///
    /// ## Single steps
    ///
    /// Call a step's tool directly, with no `run_cxt`. A target (a window or a node) is an xa11y selector
    /// string that must match exactly one element. Look first: `a11y_list_windows` lists the windows,
    /// `a11y_search` finds the nodes a selector matches (any number, with a `limit`), `a11y_tree` shows a
    /// subtree (give it `depth` and `nodes` to keep the answer small), `a11y_node_info` and
    /// `a11y_window_info` describe one. Act second (`a11y_focus` and `a11y_close_window`, which on GNOME use the handsfree Shell extension first because accessibility cannot move the focus on Wayland (their answer says `via`: `window_manager` or `accessibility`); `a11y_click`, `a11y_type_text`, `a11y_press_key` for
    /// keys such as `enter` or `ctrl+l`, `a11y_launch_program` with its arguments), and look again to check
    /// what happened. Roles in selectors are snake_case (`window`, `toolbar`, `button`, `link`, `heading`, `text_field` for an edit box, `web_area`); a role that does not exist (say `text_box`) matches nothing: a search says so in its `hint`, and a target says so in its error. `a11y_set_value` and `a11y_type_text` need a node that accepts text through accessibility: Chrome's address bar, `text_field[name="Address and search bar"]`, does not ("Text value input not supported for this element"), so there only real key presses reach it: `a11y_press_key` for keys and chords, `a11y_type_keys` for text typed into whatever has the focus. They go to the window that has the keyboard focus, which `a11y_focus` may be unable to change on Wayland, so check the focus first. There is no tool that waits: if a page or window is not ready, look again. A web
    /// page's content is in the tree only if the browser exposes it (Chrome with
    /// `--force-renderer-accessibility`).
    ///
    /// ## `run_cxt` and `args_overrides`
    ///
    /// Every step tool takes an optional `run_cxt`: `{driver_id, plan_id, run_id, step_id}`, which says
    /// where in a plan the call belongs (a call without it is a plain call). Besides those four it may
    /// carry `args_overrides`: a map from an argument's name to an `Expr` `{scheme, kind, body}`, which
    /// replaces that argument with a value computed when the step runs, for example the element found by
    /// an earlier step.
    ///
    /// * `scheme` says who reads `body`: `xa11y_stable_id` and `xa11y_selector` look an element up, `cel`
    ///   computes a value (over `steps['id']`, the results of the steps done so far).
    /// * `kind` is a free string saying what comes out: `element`, `window`, `string`, `bool`, `json`.
    ///
    /// Status: the middleware that evaluates overrides (`CoordMiddleware`, `eval_overrides`) is not built
    /// yet, so an override is accepted and ignored: the step runs with the arguments as you sent them.
    ///
    /// ## Plans and runs
    ///
    /// A plan is a JSON document: a tree of steps, each with its `id` (its position, see below) and the tool it calls (`method`, required: every step is a tool call) and its
    /// `args` (for reference: the real arguments are in the step's own call), with optional `pre_conds` and `post_conds` (CEL, kind `bool`), `warn_on_fail`, delays and
    /// a timeout. Step ids are assigned by position: `1`, `2`, `2,1`.
    ///
    /// 1. `plan_and_run` sends the plan and starts its run in one call (`plan` with its `driver`, and `run` with your `run_id`). A plan is one-shot: sending the same plan id again makes a new revision, never an error and never the old plan. The accessibility driver is `a11y` as the `driver` and `xa11y` as the `driver_id` of a `run_cxt`; either name works as `driver`. (The `plan` and `run` tools are switched off for now.)
    /// 3. The run does not call the step tools. It releases one step at a time, in order, and waits.
    ///    You call that step's tool with `run_cxt` set to
    ///    `{"driver_id": "xa11y", "plan_id": ..., "run_id": ..., "step_id": ...}`. The call waits until
    ///    the run releases the step, then runs and reports its result to the run.
    /// 4. The `run` call stays open until the run is over and reports one progress notification for each
    ///    step that finishes. Call the step tools on another request, so use a transport that handles
    ///    requests concurrently (HTTP).
    /// 5. `a11y_run_end` (with `run_cxt`) ends a run early.
    ///
    /// A step with `branches` (a list of lists of steps) picks one list, and its own result is what picks it: `true` is branch 1, `false` is branch 2, a whole number is the branch itself (from 1; a number with no such branch warns and no branch goes). Any step can have branches; the step for a question is `a11y_eval` (a `predicate` in CEL over the earlier results, `steps['1']`, whose `value` is the result). Only the chosen branch's steps are released, and their ids carry the branch: `2-1,1` is the first step of branch 1 of step 2. Use that id as `step_id` in `run_cxt`.
    ///
    /// ### Everything in one turn
    ///
    /// You do not call the steps one turn at a time. Turn what the user asks into a plan and **call all of these tools in parallel, in one response**: the `plan_and_run` call and the call of every step's tool, as several tool calls in the same message, without waiting for any call's result before sending the next. They are independent as far as you are concerned: the server orders them and holds each step call until its turn, whatever order they arrive in. Choose a `run_id` yourself (the `run_id` of `plan_and_run`'s `run`), so every step call carries its `run_cxt` from the start: `plan_id` is the plan's `id`, `step_id` is `1`, `2`, ... (`2-1,1` inside a branch: see below).
    ///
    /// * **A condition ("if Chrome is not open, open it") is a step with `branches`**: put the question in an earlier step (for example `a11y_search` for the window), then an `a11y_eval` step with the branches whose `predicate` reads it (`steps['1'].total == 0`: `true` is branch 1, the first list, `false` is branch 2, the second). **Send the calls of the steps of both branches.** The server runs the branch that is taken and rejects the calls of the other with the reason ("branch 1 was taken"); a rejected call is not an error in your plan, ignore it.
    /// * **A plan holds what you know when you send it.** The arguments of a step are fixed in its call. When a step needs something an earlier step will find (the website of the top search result, a window's title), send the first plan, read its results, then send the next plan in the same way.
    /// * A step that was skipped (its pre-condition is false) or a run that is over rejects the calls still waiting, the same way.
    /// * Your client must run the calls of a turn at the same time (HTTP); a client that runs them one after the other, as Claude Code does today, gets "The operation timed out" from `plan_and_run`, which waits for the steps. This is how handsfree is meant to be used.
    ///
    /// A false pre-condition skips the step. A step whose tool fails, or a false post-condition (unless
    /// the step is `warn_on_fail`), fails the run. A condition reads the results of the steps done so far
    /// as `steps['1']`; a step that is not done is not in `steps`, so test with `'2' in steps`.
    ///
    /// A tool called with a `run_cxt` that names no step the run is about to release waits for ever, and
    /// so does the run. Take `plan_id`, `run_id` and `step_id` exactly from the run.
    #[mcp_tool]
    pub async fn plan_and_run(
        &self,
        input: PlanAndRunInput,
        extra: RequestHandlerExtra,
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
        // Plans are one-shot: a plan sent again under an id that exists is a new revision of it,
        // never an error and never the old plan reused. The answer says which revision it got.
        let mut fresh = input.plan.clone();
        if let Some(old) = driver.get_plan(fresh.plan.id()) {
            if old.rev() >= fresh.plan.rev() {
                fresh.plan = fresh.plan.clone().with_rev(old.rev() + 1);
            }
        }
        let planned = do_plan(&self.drivers, &fresh)?;
        let ran = do_run(
            &self.drivers,
            &input.plan.driver,
            &planned.plan_id,
            Some(planned.rev),
            RunRefs {
                waiton: run.waiton.as_deref(),
                prerun: run.prerun.as_deref(),
                run_id: run.run_id.as_deref(),
            },
            &extra,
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
    // `PlannerServer` (the `plan` tool) is disabled, see above.
    RunnerServer::new(Arc::clone(drivers)).register(builder)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::{Duration, SystemTime};

    use super::*;

    /// Collects what is reported.
    #[derive(Default)]
    struct Reports(Mutex<Vec<(f64, Option<String>)>>);

    #[async_trait::async_trait]
    impl pmcp::server::progress::ProgressReporter for Reports {
        async fn report_progress(
            &self,
            progress: f64,
            _total: Option<f64>,
            message: Option<String>,
        ) -> pmcp::Result<()> {
            self.0.lock().unwrap().push((progress, message));
            Ok(())
        }
    }

    #[test]
    fn the_duckduckgo_plan_example_is_a_plan_and_run_input_with_the_ids_the_step_calls_use() {
        let input: PlanAndRunInput =
            serde_json::from_str(include_str!("examples/duckduckgo_plan_1.json")).unwrap();
        let plan = &input.plan.plan;
        assert_eq!(
            (plan.id(), input.run.run_id.as_deref()),
            ("ddg-1", Some("p1"))
        );
        let ids: Vec<String> = plan.step_ids().iter().map(|(i, _)| i.to_string()).collect();
        // The branch holds the launch: its call is `2-1,1`; the steps after it are 3 to 7.
        assert_eq!(ids, ["1", "2", "2-1,1", "3", "4", "5", "6", "7"]);
        check_plan(plan).unwrap();
        use hf_driver::Plan;
        // Every step names its tool and carries the arguments of its call, for reference, and the
        // id it says is the id its position gives.
        let methods: Vec<_> = plan
            .step_ids()
            .iter()
            .map(|(_, s)| s.method.clone().unwrap())
            .collect();
        assert_eq!(
            methods,
            [
                "a11y_search",
                "a11y_eval",
                "a11y_launch_program",
                "a11y_focus",
                "a11y_press_key",
                "a11y_type_keys",
                "a11y_press_key",
                "a11y_search"
            ]
        );
        for (id, spec) in plan.step_ids() {
            assert_eq!(spec.id.as_ref(), Some(&id));
            assert!(!spec.args.is_empty(), "step {id} has no args");
        }
        // Step 2 is the eval whose value picks the branch: true is branch 1, which opens Chrome.
        let eval = plan.step_spec("2").unwrap();
        assert!(eval.is_branch() && eval.branches.len() == 2 && eval.branches[1].is_empty());
        assert_eq!(eval.args["predicate"]["body"], "steps['1'].total == 0");
        // The step calls the plan names are the real inputs of the tools.
        let call = |spec: &hf_driver::StepSpec| {
            let mut args = serde_json::Value::Object(spec.args.clone());
            args["run_cxt"] = serde_json::json!({"driver_id": "xa11y", "plan_id": "ddg-1",
                "run_id": "p1", "step_id": spec.id.as_ref().unwrap().to_string()});
            args
        };
        let get = |id: &str| plan.step_spec(id).unwrap();
        serde_json::from_value::<hf_driver_a11y::EvalStepInput>(call(&get("2"))).unwrap();
        serde_json::from_value::<hf_driver_a11y::LaunchProgramStepInput>(call(&get("2-1,1")))
            .unwrap();
        serde_json::from_value::<hf_driver_a11y::SearchStepInput>(call(&get("7"))).unwrap();
    }

    #[test]
    fn a_step_without_a_method_or_with_a_wrong_id_is_refused_and_ids_are_written_out() {
        let plan = |steps: serde_json::Value| -> SequencePlan {
            serde_json::from_value(serde_json::json!({"id": "p", "rev": 1, "steps": steps}))
                .unwrap()
        };
        let no_method = check_plan(&plan(serde_json::json!([{"title": "x"}]))).unwrap_err();
        assert!(no_method.to_string().contains("step 1 has no `method`"));
        let wrong = check_plan(&plan(serde_json::json!([{"method": "a", "id": "2"}]))).unwrap_err();
        assert!(wrong.to_string().contains("position 1 says its id is 2"));
        let ok = plan(serde_json::json!([
            {"method": "a"},
            {"method": "b", "id": "2", "branches": [[{"method": "c"}], []]}
        ]));
        check_plan(&ok).unwrap();
        let ids: Vec<String> = ok
            .with_ids()
            .steps()
            .iter()
            .flat_map(|s| {
                std::iter::once(s.id.clone())
                    .chain(s.branches.iter().flatten().map(|b| b.id.clone()))
            })
            .map(|i| i.unwrap().to_string())
            .collect();
        assert_eq!(ids, ["1", "2", "2-1,1"]);
    }

    #[test]
    fn the_open_two_windows_example_is_a_plan_and_run_input_and_its_step_calls_parse() {
        let input: PlanAndRunInput =
            serde_json::from_str(include_str!("examples/open_two_windows.json")).unwrap();
        let ids: Vec<String> = input
            .plan
            .plan
            .step_ids()
            .iter()
            .map(|(i, _)| i.to_string())
            .collect();
        assert_eq!(ids, ["1", "2", "3"]);
        let cxt = |id: &str| {
            serde_json::json!({"driver_id": "xa11y", "plan_id": "open-two-windows",
                               "run_id": "w1", "step_id": id})
        };
        let chrome = serde_json::json!({"run_cxt": cxt("1"), "program": "google-chrome",
            "env": {"ACCESSIBILITY_ENABLED": "1"},
            "args": ["--user-data-dir=/tmp/hf-chrome-profile", "--incognito",
                     "--force-renderer-accessibility", "about:blank"]});
        let editor = serde_json::json!({"run_cxt": cxt("2"), "program": "gnome-text-editor"});
        let list = serde_json::json!({"run_cxt": cxt("3")});
        serde_json::from_value::<hf_driver_a11y::LaunchProgramStepInput>(chrome).unwrap();
        serde_json::from_value::<hf_driver_a11y::LaunchProgramStepInput>(editor).unwrap();
        serde_json::from_value::<hf_driver_a11y::ListWindowsStepInput>(list).unwrap();
    }

    #[tokio::test]
    async fn each_finished_step_is_reported_until_the_run_is_done() {
        let reports = Arc::new(Reports::default());
        let extra = RequestHandlerExtra::default().with_progress_reporter(Some(reports.clone()));
        let run = Arc::new(Run::new("p", 1));
        let doing = {
            let run = Arc::clone(&run);
            async move {
                let now = SystemTime::now();
                for id in ["1", "2"] {
                    tokio::time::sleep(Duration::from_millis(30)).await;
                    run.complete(id, now, now, serde_json::json!(id));
                }
                tokio::time::sleep(Duration::from_millis(30)).await;
                run.skip("3", "pre-condition 1 is false");
                tokio::time::sleep(Duration::from_millis(30)).await;
                "done"
            }
        };
        assert_eq!(with_progress(&run, &extra, doing).await, "done");
        let told: Vec<f64> = reports.0.lock().unwrap().iter().map(|r| r.0).collect();
        assert_eq!(told, [1.0, 2.0, 3.0]);
    }

    #[tokio::test]
    async fn without_a_progress_token_the_run_just_goes_on() {
        let run = Run::new("p", 1);
        let now = SystemTime::now();
        run.complete("1", now, now, serde_json::json!(1));
        let out = with_progress(&run, &RequestHandlerExtra::default(), async { 7 }).await;
        assert_eq!(out, 7);
    }
}
