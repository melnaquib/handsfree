//! Plans and runs, as the driver's middleware sees them.
//!
//! A [`Plan`] is what a plan id names: it decides when a step may go ([`Plan::step_turn`]) and
//! gives its steps. A [`Run`] is one execution of a plan:
//! it remembers which steps completed, when, and with what value. A driver hands them out by id,
//! see [`crate::Driver::get_plan`] and [`crate::Driver::get_run`].
//!
//! Compiles only for now: the questions marked OPEN are the owner's.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use hf_core::Expr;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::cel_seq_engine::VarMap;
use crate::plan_tree::{assign_ids, BranchDef, Node, StepId, StepSpec};
use crate::utils::{WaitError, WaitMap};

/// A plan, found by its id: the static definition. What has happened is in the [`Run`], so a
/// plan is a function of the run it is asked about, and one plan can have many runs.
///
/// The kinds (sequence, state machine, decision tree) differ in how [`Plan::next_steps`] chooses.
#[async_trait]
pub trait Plan: Send + Sync {
    /// The plan's id: what a `run_cxt` names.
    fn id(&self) -> &str;

    /// The plan's revision, a number that grows each time its definition changes. A [`Run`] names
    /// the plan id and this revision, so a run always knows which definition it followed.
    fn rev(&self) -> u64;

    /// A short human label.
    fn name(&self) -> &str;

    /// What the plan is for.
    fn descr(&self) -> &str;

    /// What kind of plan this is, a string: `"sequence"` for [`SequencePlan`].
    fn kind(&self) -> &str;

    /// The step ids that may go now, given what the run has done. With a run that has done
    /// nothing, the entry steps. Empty when there is nothing left to do.
    fn next_steps(&self, run: &Run) -> Vec<String>;

    /// The step's own settings as the plan document has them: its conditions, `warn_on_fail`,
    /// delays, `timeout_ms` and the rest, not merged with anything. What goes when a member is
    /// missing (the plan's values, the driver's settings) is [`crate::Driver::do_run_step`]'s to
    /// decide. None by default, and for an id that is not a plain step.
    fn step_spec(&self, step_id: &str) -> Option<StepSpec> {
        let _ = step_id;
        None
    }

    /// The decision a node needs before its children can go: for a branch node, its condition and
    /// how many branches it has. The run evaluates it ([`crate::Driver::do_run_branch`]) and
    /// records the branch ([`Run::choose`]). None by default, and for every id that is not a
    /// branch node.
    fn branch(&self, node_id: &str) -> Option<BranchSpec> {
        let _ = node_id;
        None
    }

    /// Whether the plan itself says a failure of this step only warns, besides what the step's own
    /// `warn_on_fail` says. By default it does not.
    fn warn_on_fail(&self, step_id: &str) -> bool {
        let _ = step_id;
        false
    }

    /// Awaited before a step of this plan runs, with the call's `run_cxt` as the JSON it came in.
    /// Empty for now.
    async fn step_turn(&self, run_cxt: Option<Value>);

    /// The plan's own wait before a step is released, in milliseconds, for a step that has none of
    /// its own. None by default (no wait).
    fn pre_delay_ms(&self) -> Option<u64> {
        None
    }

    /// The plan's own wait after a step's result came, in milliseconds, for a step that has none
    /// of its own. None by default (no wait).
    fn post_delay_ms(&self) -> Option<u64> {
        None
    }
}

/// What a branch node needs decided: the CEL expression and the number of branches. Its value is
/// the branch, from 1 (a bool is `true` = 1, `false` = 2); 0 is reserved.
#[derive(Debug, Clone, PartialEq)]
pub struct BranchSpec {
    /// The expression that picks the branch.
    pub cond: Expr,
    /// How many branches the node has.
    pub branches: u32,
}

/// The `kind` a [`SequencePlan`] has.
pub const SEQUENCE_KIND: &str = "sequence";

fn default_kind() -> String {
    SEQUENCE_KIND.to_string()
}

/// The wait before and after a step when neither the settings nor the step say, in milliseconds.
pub const DEFAULT_STEP_DELAY_MS: u64 = 3000;

fn default_delay_ms() -> u64 {
    DEFAULT_STEP_DELAY_MS
}

fn is_default_delay(v: &u64) -> bool {
    *v == DEFAULT_STEP_DELAY_MS
}

#[doc = include_str!("../docs/plan/overview.md")]
// The other paragraphs are left out of the schema on purpose: the schema is copied into the tool list
// the model reads on every turn, and the server instructions carry the same text once. To put one
// back, remove its `//`.
// #[doc = ""]
// #[doc = include_str!("../docs/plan/plan_and_step_tools.md")]
// #[doc = ""]
// #[doc = include_str!("../docs/plan/running_a_step.md")]
// #[doc = ""]
// #[doc = include_str!("../docs/plan/one_turn.md")]
// #[doc = ""]
// #[doc = include_str!("../docs/plan/example_one_turn.md")]
// #[doc = ""]
// #[doc = "```json"]
// #[doc = include_str!("../docs/plan/example_one_turn.json")]
// #[doc = "```"]
// #[doc = ""]
// #[doc = include_str!("../docs/plan/example_seq.md")]
// #[doc = ""]
// #[doc = "```json"]
// #[doc = include_str!("../docs/plan/example_seq.json")]
// #[doc = "```"]
// #[doc = ""]
// #[doc = include_str!("../docs/plan/example_with_if.md")]
// #[doc = ""]
// #[doc = "```json"]
// #[doc = include_str!("../docs/plan/example_with_if.json")]
// #[doc = "```"]
// #[doc = ""]
// #[doc = include_str!("../docs/plan/example_with_loop.md")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SequencePlan {
    /// The plan's id.
    id: String,
    /// The revision, growing each time the definition changes.
    rev: u64,
    /// A short human label.
    #[serde(default)]
    name: String,
    /// What the plan is for.
    #[serde(default)]
    descr: String,
    /// What runs the plan; `"sequence"` when missing.
    #[serde(default = "default_kind")]
    kind: String,
    /// Ids of steps whose failure only warns, besides the steps that say so themselves.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    warn_on_fail: BTreeSet<String>,
    /// The wait before a step is released, in milliseconds, unless the step has its own
    /// (`pre_delay_ms`) or the settings say. 3000 when missing.
    #[serde(default = "default_delay_ms", skip_serializing_if = "is_default_delay")]
    pre_delay_ms: u64,
    /// The wait after a step's result came, in milliseconds, unless the step has its own
    /// (`post_delay_ms`) or the settings say. 3000 when missing.
    #[serde(default = "default_delay_ms", skip_serializing_if = "is_default_delay")]
    post_delay_ms: u64,
    /// The top-level nodes, in order.
    #[serde(default)]
    steps: Vec<Node>,
}

impl SequencePlan {
    /// A plan with no steps, named after its id.
    pub fn new(id: impl Into<String>) -> Self {
        let id = id.into();
        Self {
            name: id.clone(),
            id,
            rev: 1,
            descr: String::new(),
            kind: default_kind(),
            warn_on_fail: BTreeSet::new(),
            pre_delay_ms: DEFAULT_STEP_DELAY_MS,
            post_delay_ms: DEFAULT_STEP_DELAY_MS,
            steps: Vec::new(),
        }
    }

    /// Sets the plan's wait before and after each step, in milliseconds (the default is 3000).
    #[must_use]
    pub fn with_delays(mut self, pre_delay_ms: u64, post_delay_ms: u64) -> Self {
        self.pre_delay_ms = pre_delay_ms;
        self.post_delay_ms = post_delay_ms;
        self
    }

    /// Sets the revision (the default is 1).
    #[must_use]
    pub fn with_rev(mut self, rev: u64) -> Self {
        self.rev = rev;
        self
    }

    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    #[must_use]
    pub fn with_descr(mut self, descr: impl Into<String>) -> Self {
        self.descr = descr.into();
        self
    }

    /// Sets the tree: the top-level nodes, in order.
    #[must_use]
    pub fn with_nodes(mut self, nodes: Vec<Node>) -> Self {
        self.steps = nodes;
        self
    }

    /// Marks a step id whose failure only warns.
    #[must_use]
    pub fn with_warn_on_fail(mut self, step_id: impl Into<String>) -> Self {
        self.warn_on_fail.insert(step_id.into());
        self
    }

    /// The top-level nodes.
    #[must_use]
    pub fn steps(&self) -> &[Node] {
        &self.steps
    }

    /// Every node with its id, see [`assign_ids`].
    #[must_use]
    pub fn step_ids(&self) -> Vec<(StepId, &Node)> {
        assign_ids(&self.steps)
    }

    /// The branch node with this id.
    fn branch_node(&self, node_id: &str) -> Option<&BranchDef> {
        let id: StepId = node_id.parse().ok()?;
        self.step_ids().into_iter().find_map(|(i, n)| match n {
            Node::Branch(b) if i == id => Some(b),
            _ => None,
        })
    }

    /// The plain step with this id.
    fn step(&self, step_id: &str) -> Option<&StepSpec> {
        let id: StepId = step_id.parse().ok()?;
        self.step_ids().into_iter().find_map(|(i, n)| match n {
            Node::Step(s) if i == id => Some(s),
            _ => None,
        })
    }
}

/// Where a walk of the tree got to.
enum Walk {
    /// The step that goes next, or the branch node that needs deciding.
    Step(String),
    /// A node that cannot be run yet: its id and what it is.
    Unsupported(String, &'static str),
    /// Nothing left in these nodes.
    Done,
}

/// What the run has done, as the walk reads it.
struct Progress<'a> {
    done: &'a BTreeMap<String, Completed>,
    skipped: &'a BTreeMap<String, String>,
    chosen: &'a BTreeMap<String, u32>,
}

fn walk(nodes: &[Node], parent: Option<&StepId>, run: &Progress<'_>) -> Walk {
    for (i, node) in nodes.iter().enumerate() {
        let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let id = match parent {
            Some(p) => p.child(n),
            None => StepId::top(n),
        };
        let Ok(id) = id else { continue };
        let text = id.to_string();
        match node {
            Node::Step(_) => {
                if !run.done.contains_key(&text) && !run.skipped.contains_key(&text) {
                    return Walk::Step(text);
                }
            }
            Node::Sequence(s) => match walk(&s.steps, Some(&id), run) {
                Walk::Done => {}
                other => return other,
            },
            Node::Loop(_) => return Walk::Unsupported(text, "loop"),
            Node::Branch(b) => {
                if run.skipped.contains_key(&text) {
                    continue;
                }
                // Not decided yet: the node itself goes, for the run to decide.
                let Some(&branch) = run.chosen.get(&text) else {
                    return Walk::Step(text);
                };
                let nodes = match branch {
                    1 => &b.then,
                    2 => &b.else_,
                    _ => continue,
                };
                let Ok(under) = id.with_branch(branch) else {
                    continue;
                };
                match walk(nodes, Some(&under), run) {
                    Walk::Done => {}
                    other => return other,
                }
            }
        }
    }
    Walk::Done
}

#[async_trait]
impl Plan for SequencePlan {
    fn id(&self) -> &str {
        &self.id
    }

    fn rev(&self) -> u64 {
        self.rev
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn descr(&self) -> &str {
        &self.descr
    }

    fn kind(&self) -> &str {
        &self.kind
    }

    /// The first step in tree order the run has neither completed nor skipped, none once the
    /// run has ended. A branch node the run has not decided yet is given as itself
    /// ([`Plan::branch`]); once it is decided only the chosen branch's steps are walked. At a
    /// `loop` node the run is failed (`Run::fail`, naming the node), because loops are not
    /// supported yet, and none goes.
    fn next_steps(&self, run: &Run) -> Vec<String> {
        if run.ended().is_some() {
            return Vec::new();
        }
        let (done, skipped, chosen) = (run.completed(), run.skipped(), run.branches());
        let progress = Progress {
            done: &done,
            skipped: &skipped,
            chosen: &chosen,
        };
        match walk(&self.steps, None, &progress) {
            Walk::Step(id) => vec![id],
            Walk::Unsupported(id, what) => {
                run.fail(&id, format!("{what} node {id} is not supported yet"));
                Vec::new()
            }
            Walk::Done => Vec::new(),
        }
    }

    fn step_spec(&self, step_id: &str) -> Option<StepSpec> {
        self.step(step_id).cloned()
    }

    fn branch(&self, node_id: &str) -> Option<BranchSpec> {
        self.branch_node(node_id).map(|b| BranchSpec {
            cond: b.cond.clone(),
            branches: 2,
        })
    }

    fn warn_on_fail(&self, step_id: &str) -> bool {
        self.warn_on_fail.contains(step_id)
    }

    async fn step_turn(&self, _run_cxt: Option<Value>) {}

    fn pre_delay_ms(&self) -> Option<u64> {
        Some(self.pre_delay_ms)
    }

    fn post_delay_ms(&self) -> Option<u64> {
        Some(self.post_delay_ms)
    }
}

/// What a step's tool gave back, and when: what [`crate::Driver::complete_step`] is told.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolResult {
    /// What the tool returned.
    pub step_result: Value,
    /// When the tool's result came.
    pub timestamp: SystemTime,
}

impl ToolResult {
    #[must_use]
    pub fn new(step_result: Value, timestamp: SystemTime) -> Self {
        Self {
            step_result,
            timestamp,
        }
    }
}

/// What a completed step left behind.
#[derive(Debug, Clone, PartialEq)]
pub struct Completed {
    pub start: SystemTime,
    pub end: SystemTime,
    pub value: Value,
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// Ended by `run_end` with `success = true`.
    Success,
    /// Ended by `run_end` with `success = false`, or stopped by a step that failed.
    Failure,
    /// Ended by `run_end` without saying.
    Unspecified,
}

impl RunEnd {
    /// The end `run_end(success)` means.
    #[must_use]
    pub fn from_success(success: Option<bool>) -> Self {
        match success {
            Some(true) => RunEnd::Success,
            Some(false) => RunEnd::Failure,
            None => RunEnd::Unspecified,
        }
    }
}

/// A step that failed and what it said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFailure {
    pub step_id: String,
    pub message: String,
}

#[derive(Debug, Default)]
struct RunState {
    completed: BTreeMap<String, Completed>,
    ended: Option<RunEnd>,
    /// The step that ended the run: `run_end`, or the step whose failure stopped it.
    end_step_id: Option<String>,
    failure: Option<StepFailure>,
    /// Steps skipped because a pre-condition failed, with the condition's message.
    skipped: BTreeMap<String, String>,
    warnings: Vec<StepFailure>,
    /// The result of every completed step by step id, shared as one value: what conditions read
    /// as `steps[step_id]`. A completion makes a new map, so a reader's copy never changes.
    results: Arc<VarMap>,
    /// The driver is done with the run (its steps ran out, or it ended or failed).
    done: bool,
    /// The branch chosen at each branch node, by node id.
    branches: BTreeMap<String, u32>,
    /// The values of each step's pre-conditions, in order.
    pre_conds: BTreeMap<String, Vec<bool>>,
    /// The values of each step's post-conditions, in order.
    post_conds: BTreeMap<String, Vec<bool>>,
}

/// One execution of a plan, found by its id. It keeps in memory which steps completed, when and
/// with what value. A struct, not a trait: there is one kind of run. If runs ever need to be
/// stored somewhere else, the storage becomes the trait, not the run.
#[derive(Debug)]
pub struct Run {
    /// The run's id; none until the run is given one (by [`Run::with_id`] or when it is added).
    id: Option<String>,
    plan_id: String,
    plan_rev: u64,
    /// A run that has to be over before this one starts, if any.
    prerun: Option<String>,
    /// An arbitrary string that marks readiness for this specific run; none if the run has no such
    /// mark.
    waiton: Option<String>,
    state: Mutex<RunState>,
    /// Woken whenever the run's state changes, so [`Run::wait_until`] can wait without polling.
    changed: tokio::sync::Notify,
}

impl Run {
    /// A run of revision `plan_rev` of the plan `plan_id`.
    pub fn new(plan_id: impl Into<String>, plan_rev: u64) -> Self {
        Self {
            id: None,
            plan_id: plan_id.into(),
            plan_rev,
            prerun: None,
            waiton: None,
            state: Mutex::default(),
            changed: tokio::sync::Notify::new(),
        }
    }

    /// Gives the run its id. Without one, the driver assigns it when the run is added.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The run's id, none until it has one.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Names a run that comes before this one.
    #[must_use]
    pub fn with_prerun(mut self, prerun: impl Into<String>) -> Self {
        self.prerun = Some(prerun.into());
        self
    }

    /// Sets the string that marks readiness for this run.
    #[must_use]
    pub fn with_waiton(mut self, waiton: impl Into<String>) -> Self {
        self.waiton = Some(waiton.into());
        self
    }

    /// The id of the run that comes before this one.
    #[must_use]
    pub fn prerun(&self) -> Option<&str> {
        self.prerun.as_deref()
    }

    /// The string that marks readiness for this run.
    #[must_use]
    pub fn waiton(&self) -> Option<&str> {
        self.waiton.as_deref()
    }

    /// A pre-condition of the step failed: the step is skipped and the run goes on.
    pub fn skip(&self, step_id: &str, message: impl Into<String>) {
        self.state()
            .skipped
            .insert(step_id.to_string(), message.into());
        self.changed.notify_waiters();
    }

    /// Records the branch a branch node goes into (from 1): the walk then goes through that
    /// branch's steps and no other.
    pub fn choose(&self, node_id: &str, branch: u32) {
        self.state().branches.insert(node_id.to_string(), branch);
        self.changed.notify_waiters();
    }

    /// The branches chosen so far, by node id.
    #[must_use]
    pub fn branches(&self) -> BTreeMap<String, u32> {
        self.state().branches.clone()
    }

    /// Whether the run is through with this id: it completed, was skipped, or is a branch node
    /// that has been decided.
    #[must_use]
    pub fn is_finished(&self, id: &str) -> bool {
        let st = self.state();
        st.completed.contains_key(id) || st.skipped.contains_key(id) || st.branches.contains_key(id)
    }

    /// The skipped steps, by step id, with why.
    #[must_use]
    pub fn skipped(&self) -> BTreeMap<String, String> {
        self.state().skipped.clone()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, RunState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The id of the plan this is a run of.
    #[must_use]
    pub fn plan_id(&self) -> &str {
        &self.plan_id
    }

    /// The revision of the plan this run follows.
    #[must_use]
    pub fn plan_rev(&self) -> u64 {
        self.plan_rev
    }

    /// Records that a step finished: when it started, when it ended and what it returned.
    /// Completing a step again replaces what was recorded.
    pub fn complete(&self, step_id: &str, start: SystemTime, end: SystemTime, value: Value) {
        let mut st = self.state();
        Arc::make_mut(&mut st.results).insert(step_id.to_string(), value.clone());
        st.completed
            .insert(step_id.to_string(), Completed { start, end, value });
        drop(st);
        self.changed.notify_waiters();
    }

    /// The results of the steps completed so far by step id, as one shared map (no copy of the
    /// values): what the engine reads as `steps`.
    #[must_use]
    pub fn results(&self) -> Arc<VarMap> {
        Arc::clone(&self.state().results)
    }

    /// Records the values of a step's pre-conditions, in order.
    pub fn set_pre_conds(&self, step_id: &str, values: Vec<bool>) {
        self.state().pre_conds.insert(step_id.to_string(), values);
    }

    /// Records the values of a step's post-conditions, in order.
    pub fn set_post_conds(&self, step_id: &str, values: Vec<bool>) {
        self.state().post_conds.insert(step_id.to_string(), values);
    }

    /// The values of a step's pre-conditions, once they were evaluated.
    #[must_use]
    pub fn pre_conds(&self, step_id: &str) -> Option<Vec<bool>> {
        self.state().pre_conds.get(step_id).cloned()
    }

    /// The values of a step's post-conditions, once they were evaluated.
    #[must_use]
    pub fn post_conds(&self, step_id: &str) -> Option<Vec<bool>> {
        self.state().post_conds.get(step_id).cloned()
    }

    /// The driver is done with this run: its steps ran out (or it ended or failed). A finished run
    /// gives its id up, so the same id can be used for a new run.
    pub fn finish(&self) {
        self.state().done = true;
        self.changed.notify_waiters();
    }

    /// Whether the run is over: it ended or failed, or the driver finished it.
    #[must_use]
    pub fn is_over(&self) -> bool {
        let st = self.state();
        st.done || st.ended.is_some()
    }

    /// Why this step will not run, if it will not: it was skipped, it already ran, a branch node
    /// above it chose another branch (or was skipped), or the run is over without it. None while it
    /// still may run. A tool call for such a step is rejected with this text instead of waiting.
    #[must_use]
    pub fn dead_reason(&self, step_id: &str) -> Option<String> {
        let st = self.state();
        if let Some(why) = st.skipped.get(step_id) {
            return Some(format!("step {step_id} was skipped: {why}"));
        }
        if st.completed.contains_key(step_id) {
            return Some(format!("step {step_id} already ran"));
        }
        if let Ok(id) = step_id.parse::<StepId>() {
            for (i, segment) in id.segments().iter().enumerate() {
                let Some(branch) = segment.branch else {
                    continue;
                };
                let Some(node) = id.node_at(i + 1).map(|n| n.to_string()) else {
                    continue;
                };
                if st.skipped.contains_key(&node) {
                    return Some(format!(
                        "step {step_id} is in branch {branch} of node {node}, which was skipped"
                    ));
                }
                match st.branches.get(&node) {
                    Some(&chosen) if chosen != branch => {
                        return Some(format!(
                            "step {step_id} is in branch {branch} of node {node}, and branch {chosen} was taken"
                        ));
                    }
                    _ => {}
                }
            }
        }
        if st.done || st.ended.is_some() {
            return Some(format!("the run is over and step {step_id} did not run"));
        }
        None
    }

    /// Waits until [`Run::dead_reason`] says the step will not run, and gives the reason.
    pub async fn wait_dead(&self, step_id: &str) -> String {
        self.wait_until(|r| r.dead_reason(step_id).is_some()).await;
        self.dead_reason(step_id)
            .unwrap_or_else(|| format!("step {step_id} will not run"))
    }

    /// The steps completed so far, by step id.
    #[must_use]
    pub fn completed(&self) -> BTreeMap<String, Completed> {
        self.state().completed.clone()
    }

    /// Ends the run, as the `run_end` step does: `end_step_id` is that step's id. The first end
    /// stays; a later one is ignored and gives `false`.
    pub fn end(&self, step_id: &str, success: Option<bool>) -> bool {
        let mut st = self.state();
        if st.end_step_id.is_some() {
            return false;
        }
        st.end_step_id = Some(step_id.to_string());
        st.ended = Some(RunEnd::from_success(success));
        drop(st);
        self.changed.notify_waiters();
        true
    }

    /// A step failed and the plan does not say to go on: records it and ends the run with
    /// [`RunEnd::Failure`], that step being the end step.
    pub fn fail(&self, step_id: &str, message: impl Into<String>) {
        let mut st = self.state();
        st.failure.get_or_insert(StepFailure {
            step_id: step_id.to_string(),
            message: message.into(),
        });
        if st.end_step_id.is_none() {
            st.end_step_id = Some(step_id.to_string());
            st.ended = Some(RunEnd::Failure);
        }
        drop(st);
        self.changed.notify_waiters();
    }

    /// A step failed and the plan says to go on (`warn_on_fail`): records a warning only.
    pub fn warn(&self, step_id: &str, message: impl Into<String>) {
        self.state().warnings.push(StepFailure {
            step_id: step_id.to_string(),
            message: message.into(),
        });
    }

    /// The id of the step that ended the run. If it is set the run is over.
    #[must_use]
    pub fn end_step_id(&self) -> Option<String> {
        self.state().end_step_id.clone()
    }

    /// How the run ended, none while it goes on.
    #[must_use]
    pub fn ended(&self) -> Option<RunEnd> {
        self.state().ended
    }

    /// The failure that stopped the run, if one did.
    #[must_use]
    pub fn failure(&self) -> Option<StepFailure> {
        self.state().failure.clone()
    }

    /// Waits until `done(self)` is true, checking again each time the run changes. Returns at once
    /// if it is already true.
    pub async fn wait_until(&self, done: impl Fn(&Run) -> bool) {
        loop {
            let notified = self.changed.notified();
            tokio::pin!(notified);
            // Register before checking, so a change between the check and the wait is not lost.
            notified.as_mut().enable();
            if done(self) {
                return;
            }
            notified.await;
        }
    }

    /// The failures that only warned.
    #[must_use]
    pub fn warnings(&self) -> Vec<StepFailure> {
        self.state().warnings.clone()
    }
}

/// A plan revision that was added twice: a revision never changes, so the second add is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateRev {
    pub plan_id: String,
    pub rev: u64,
}

impl std::fmt::Display for DuplicateRev {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "plan {} revision {} already exists; a revision is immutable",
            self.plan_id, self.rev
        )
    }
}

impl std::error::Error for DuplicateRev {}

/// Why a driver refused a plan or a run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DriverPlanError {
    /// The driver has no store for plans and runs.
    #[error("this driver does not support {0}")]
    Unsupported(&'static str),
    /// The plan id and rev already exist.
    #[error("{0}")]
    DuplicatePlan(#[from] DuplicateRev),
    /// A run names a plan id and rev the driver does not have.
    #[error("unknown plan {plan_id} revision {rev}")]
    UnknownPlan { plan_id: String, rev: u64 },
    /// A run names a `prerun` the driver does not have.
    #[error("unknown prerun run `{0}`")]
    UnknownPrerun(String),
    /// The driver has no run with this id.
    #[error("unknown run `{0}`")]
    UnknownRun(String),
    /// A run id is already taken.
    #[error("run `{0}` already exists")]
    DuplicateRun(String),
    /// A run id is empty.
    #[error("run id is empty")]
    EmptyRunId,
}

/// The plans and the runs a driver knows. Every revision of a plan is kept, keyed by (plan id,
/// rev); a revision never changes. Runs are in a [`WaitMap`] by id. A lookup may wait for the
/// plan or run to be added; the caller says for how long (it takes the time from the setting
/// `run.plan_max_time_secs`).
#[derive(Debug, Default)]
pub struct PlanRuns {
    /// Every revision, by (id, rev), for exact lookups and waits.
    plans: WaitMap<(String, u64), Arc<dyn Plan>>,
    /// The latest revision of each id, for lookups and waits by id.
    latest: WaitMap<String, Arc<dyn Plan>>,
    /// The revisions of each id, sorted. Also the lock that makes an add atomic.
    revs: Mutex<BTreeMap<String, BTreeSet<u64>>>,
    runs: WaitMap<String, Arc<Run>>,
    /// Counts the ids given to runs that came without one.
    next_run: AtomicU64,
}

impl PlanRuns {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a plan under its id and rev. A new rev of a known id is added next to the others.
    ///
    /// # Errors
    /// [`DuplicateRev`] if that id and rev already exist: a revision is immutable.
    pub fn add_plan(&self, plan: Arc<dyn Plan>) -> Result<(), DuplicateRev> {
        let id = plan.id().to_string();
        let rev = plan.rev();
        let mut revs = self
            .revs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let set = revs.entry(id.clone()).or_default();
        if !set.insert(rev) {
            return Err(DuplicateRev { plan_id: id, rev });
        }
        let is_latest = set.last() == Some(&rev);
        self.plans.insert((id.clone(), rev), Arc::clone(&plan));
        if is_latest {
            self.latest.insert(id, plan);
        }
        Ok(())
    }

    /// Adds a run after checking it: its plan id and rev must exist here, a `prerun` must name a
    /// run that exists, and its id must be free. A run without an id gets one (`run-1`, `run-2`...).
    /// Answers the run's id.
    ///
    /// # Errors
    /// [`DriverPlanError::UnknownPlan`], [`DriverPlanError::UnknownPrerun`],
    /// [`DriverPlanError::DuplicateRun`] or [`DriverPlanError::EmptyRunId`].
    pub fn submit_run(&self, mut run: Run) -> Result<String, DriverPlanError> {
        if self.get_plan_rev(run.plan_id(), run.plan_rev()).is_none() {
            return Err(DriverPlanError::UnknownPlan {
                plan_id: run.plan_id.clone(),
                rev: run.plan_rev,
            });
        }
        if let Some(pre) = run.prerun() {
            if self.get_run(pre).is_none() {
                return Err(DriverPlanError::UnknownPrerun(pre.to_string()));
            }
        }
        let id = match run.id.clone() {
            Some(id) if id.trim().is_empty() => return Err(DriverPlanError::EmptyRunId),
            // An id in use is an error while its run goes on; a run that has ended gives its id
            // up, so the same prompt can be sent again (plans are one-shot while handsfree is
            // developed).
            Some(id) if self.get_run(&id).is_some_and(|r| !r.is_over()) => {
                return Err(DriverPlanError::DuplicateRun(id))
            }
            Some(id) => id,
            None => loop {
                let n = self.next_run.fetch_add(1, Ordering::Relaxed) + 1;
                let id = format!("run-{n}");
                if self.get_run(&id).is_none() {
                    break id;
                }
            },
        };
        run.id = Some(id.clone());
        self.runs.insert(id.clone(), Arc::new(run));
        Ok(id)
    }

    /// The revisions known for `plan_id`, sorted. Empty if the plan is unknown.
    #[must_use]
    pub fn plan_revs(&self, plan_id: &str) -> Vec<u64> {
        self.revs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(plan_id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Adds a run under `run_id`, replacing one with that id.
    pub fn add_run(&self, run_id: impl Into<String>, run: Arc<Run>) {
        self.runs.insert(run_id.into(), run);
    }

    /// The latest revision of the plan now, if it was added.
    #[must_use]
    pub fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>> {
        self.latest.get(&plan_id.to_string())
    }

    /// The exact revision of the plan now, if it was added.
    #[must_use]
    pub fn get_plan_rev(&self, plan_id: &str, rev: u64) -> Option<Arc<dyn Plan>> {
        self.plans.get(&(plan_id.to_string(), rev))
    }

    /// The plan a run follows: the exact (id, rev) the run names, not the latest.
    #[must_use]
    pub fn run_plan(&self, run_id: &str) -> Option<Arc<dyn Plan>> {
        let run = self.get_run(run_id)?;
        self.get_plan_rev(run.plan_id(), run.plan_rev())
    }

    /// The run now, if it was added.
    #[must_use]
    pub fn get_run(&self, run_id: &str) -> Option<Arc<Run>> {
        self.runs.get(&run_id.to_string())
    }

    /// The latest revision of the plan, waiting up to `max_wait` for the plan to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_plan(
        &self,
        plan_id: &str,
        max_wait: Duration,
    ) -> Result<Arc<dyn Plan>, WaitError> {
        self.latest.wait(&plan_id.to_string(), max_wait).await
    }

    /// The exact revision of the plan, waiting up to `max_wait` for it to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_plan_rev(
        &self,
        plan_id: &str,
        rev: u64,
        max_wait: Duration,
    ) -> Result<Arc<dyn Plan>, WaitError> {
        self.plans.wait(&(plan_id.to_string(), rev), max_wait).await
    }

    /// The run, waiting up to `max_wait` for it to be added.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] if it was not added in time.
    pub async fn wait_run(&self, run_id: &str, max_wait: Duration) -> Result<Arc<Run>, WaitError> {
        self.runs.wait(&run_id.to_string(), max_wait).await
    }

    /// Forgets a finished run.
    pub fn remove_run(&self, run_id: &str) -> Option<Arc<Run>> {
        self.runs.remove(&run_id.to_string())
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
