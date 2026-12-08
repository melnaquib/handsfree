//! The driver. Its steps are not registered yet.

use std::fmt;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, SystemTime};

use crate::clipboard::ClipboardPort;
use dashmap::DashMap;
use hf_driver::utils::WaitMap;
use hf_driver::{
    human, ApprovalMode, Call, CelSeqEngine, CompleteStepHook, Driver, DriverHooks,
    DriverPlanError, DriverRunContext, Plan, PlanRuns, ReportProgress, Run, StepError, StepSet,
    StepTurn, ToolResult, VarMap,
};
use xa11y::Provider;

/// Runs a step's blocking body on tokio's blocking pool and awaits it, so xa11y, process and
/// clipboard calls never hold a runtime worker. The closure owns everything it needs (the step
/// clones the driver and moves its input in) and resolves its target inside, so no xa11y element
/// is held across an `.await`.
///
/// # Errors
/// What the closure returns; a panic in it (or a pool that was shut down) is a
/// [`StepError::Failed`], never a panic in the server.
pub(crate) async fn blocking<T, F>(f: F) -> Result<T, StepError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, StepError> + Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(StepError::failed)?
}

const DESCRIPTION: &str = "Accessibility driver (xa11y)";

/// How long `step_turn` waits for a run it does not know yet to be added: a client that sends the
/// run's tool call and its steps' tool calls in one turn may have a step's call arrive first.
const RUN_APPEARS_WITHIN: Duration = Duration::from_secs(10);

/// How long after a keyboard was made before keys are sent with it.
const NEW_KEYBOARD_SETTLE: Duration = Duration::from_millis(600);

/// A step of a run: plan id, run id, step id.
type StepKey = (String, String, String);

/// What a step's tool gave: its result, or its error as text.
type ToolEnd = Result<ToolResult, String>;

/// The key of a step of a run, if the run has an id.
fn run_step_key(run: &Run, step_id: &str) -> Option<StepKey> {
    Some((
        run.plan_id().to_string(),
        run.id()?.to_string(),
        step_id.to_string(),
    ))
}

/// The key of the step a `run_cxt` (as the JSON it came in) names, if it names a run this driver
/// has and `has_run` says so.
fn step_key(run_cxt: Option<&serde_json::Value>) -> Option<StepKey> {
    let cxt: hf_core::RunContext = serde_json::from_value(run_cxt?.clone()).ok()?;
    Some((cxt.plan_id, cxt.run_id, cxt.step_id))
}

/// The approval timeout of a driver built without one (the `run.approval_timeout_secs` default).
const DEFAULT_APPROVAL_TIMEOUT: Duration = Duration::from_secs(120);

/// The accessibility driver. A step acts on the target it is given; the driver itself holds only
/// nothing else. A clone is the same driver: they share their state.
#[derive(Debug, Default, Clone)]
pub struct A11yDriver {
    inner: Arc<Inner>,
}

struct Inner {
    /// The plans and runs this driver knows.
    plan_runs: PlanRuns,
    /// The accessibility provider; none means the platform's own, found on first use.
    provider: Option<Arc<dyn Provider>>,
    /// The keyboard and pointer; none means the platform's own, found on first use.
    input: Option<xa11y::input::InputSim>,
    /// The platform's own keyboard, made on first use and shared: on Linux building one makes a
    /// virtual uinput device, which the compositor needs a moment to notice, and keys sent at once
    /// by a device made for one call are lost.
    input_cache: Mutex<Option<xa11y::input::InputSim>>,
    /// What activates and closes windows where accessibility cannot; none means the platform's own
    /// (the GNOME Shell extension on a GNOME session).
    windows: Option<Arc<dyn crate::windows::WindowManager>>,
    clipboard: ClipboardPort,
    /// How a sequence is approved unless a call asks for stricter.
    sequence_approval: ApprovalMode,
    /// How long the host waits for the human to answer an approval request.
    approval_timeout: Duration,
    /// The engine of each run that was started ([`Driver::init_run`]), by run id.
    engines: DashMap<String, Arc<CelSeqEngine>>,
    /// When a step was released ([`Driver::run_step`] adds the key); `step_turn` waits for it.
    step_start: WaitMap<StepKey, SystemTime>,
    /// What a step's tool gave ([`Driver::complete_step`] adds it); `run_step` waits for it.
    tool_results: WaitMap<StepKey, ToolEnd>,

    /// The settings' wait before a step, milliseconds; it beats the step's and the plan's.
    pre_delay_ms: Option<u64>,
    /// The settings' wait after a step's result, milliseconds.
    post_delay_ms: Option<u64>,
}

impl Default for Inner {
    fn default() -> Self {
        Inner {
            plan_runs: PlanRuns::default(),
            provider: None,
            input: None,
            input_cache: Mutex::new(None),
            windows: None,
            clipboard: ClipboardPort::default(),
            sequence_approval: ApprovalMode::default(),
            approval_timeout: DEFAULT_APPROVAL_TIMEOUT,
            engines: DashMap::new(),
            step_start: WaitMap::new(),
            tool_results: WaitMap::new(),
            pre_delay_ms: None,
            post_delay_ms: None,
        }
    }
}

impl A11yDriver {
    /// A driver whose clipboard steps use `clipboard` (tests give one with fakes).
    pub fn with_clipboard(clipboard: ClipboardPort) -> Self {
        A11yDriver {
            inner: Arc::new(Inner {
                clipboard,
                ..Inner::default()
            }),
        }
    }

    /// A driver with the run settings: the approval mode and timeout, and the step delays that beat
    /// a plan's.
    #[must_use]
    pub fn from_settings(settings: &hf_config::Settings) -> Self {
        let run = &settings.run;
        Self::with_approval(run.sequence_approval, run.approval_timeout())
            .with_step_delays(run.pre_step_delay_ms, run.post_step_delay_ms)
    }

    /// A driver with the approval settings of the host: `sequence_approval` is what
    /// [`Driver::sequence_approval`] returns (a call may only tighten it) and `approval_timeout` is
    /// how long the host waits for the human to answer an approval request. Without it the mode is
    /// `at_start` and the timeout 120 s. `hf_config::SequenceApproval` converts into the mode.
    #[must_use]
    pub fn with_approval(
        sequence_approval: impl Into<ApprovalMode>,
        approval_timeout: Duration,
    ) -> Self {
        A11yDriver {
            inner: Arc::new(Inner {
                sequence_approval: sequence_approval.into(),
                approval_timeout,
                ..Inner::default()
            }),
        }
    }

    /// Sets the settings' wait before and after each plan step, in milliseconds: when given they
    /// beat the step's and the plan's own. Does nothing on a driver that was cloned.
    #[must_use]
    pub fn with_step_delays(mut self, pre_ms: Option<u64>, post_ms: Option<u64>) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.pre_delay_ms = pre_ms;
            inner.post_delay_ms = post_ms;
        }
        self
    }

    /// The engine of the run `run_id`, once [`Driver::init_run`] made it.
    #[must_use]
    pub fn engine(&self, run_id: &str) -> Option<Arc<CelSeqEngine>> {
        self.inner.engines.get(run_id).map(|e| Arc::clone(&e))
    }

    /// How long the host waits for the human to answer an approval request.
    #[must_use]
    pub fn approval_timeout(&self) -> Duration {
        self.inner.approval_timeout
    }

    /// The settings' wait before and after each plan step, in milliseconds, if they set one.
    #[must_use]
    pub fn step_delays(&self) -> (Option<u64>, Option<u64>) {
        (self.inner.pre_delay_ms, self.inner.post_delay_ms)
    }

    /// The configured sequence approval mode, the same value [`Driver::sequence_approval`] returns.
    #[must_use]
    pub fn approval_mode(&self) -> ApprovalMode {
        self.inner.sequence_approval
    }

    pub(crate) fn clipboard(&self) -> &ClipboardPort {
        &self.inner.clipboard
    }
}

impl fmt::Debug for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Inner")
            .field("plan_runs", &self.plan_runs)
            .field("provider", &self.provider.as_ref().map(|_| "custom"))
            .finish_non_exhaustive()
    }
}

impl A11yDriver {
    /// A driver that searches the given provider's tree, such as xa11y's in-memory mock.
    pub fn with_provider(provider: Arc<dyn Provider>) -> Self {
        A11yDriver {
            inner: Arc::new(Inner {
                provider: Some(provider),
                // A driver over a given provider (a mock, in tests) must not reach the real desktop.
                windows: Some(Arc::new(crate::windows::NoWindows)),
                ..Inner::default()
            }),
        }
    }

    /// A driver whose windows are activated and closed by `windows` (tests give a fake).
    #[must_use]
    pub fn with_window_manager(mut self, windows: Arc<dyn crate::windows::WindowManager>) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.windows = Some(windows);
        }
        self
    }

    /// A driver whose keys go to `input`, such as one built over a recording backend for tests.
    #[must_use]
    pub fn with_input(mut self, input: xa11y::input::InputSim) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.input = Some(input);
        }
        self
    }

    /// The plans and runs this driver knows, by id.
    #[must_use]
    pub fn plan_runs(&self) -> &PlanRuns {
        &self.inner.plan_runs
    }

    /// What activates and closes windows before accessibility is tried: the one given, else the
    /// GNOME Shell extension on a GNOME session, else none.
    pub(crate) fn window_manager(&self) -> Option<Arc<dyn crate::windows::WindowManager>> {
        static GNOME: OnceLock<Option<Arc<dyn crate::windows::WindowManager>>> = OnceLock::new();
        self.inner.windows.clone().or_else(|| {
            GNOME
                .get_or_init(|| {
                    crate::windows::GnomeWindows::session_is_gnome()
                        .then(|| Arc::new(crate::windows::GnomeWindows::new()) as Arc<_>)
                })
                .clone()
        })
    }

    /// The keyboard a step sends keys with.
    pub(crate) fn input(&self) -> Result<xa11y::input::InputSim, StepError> {
        if let Some(input) = &self.inner.input {
            return Ok(input.clone());
        }
        let mut slot = self
            .inner
            .input_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(input) = &*slot {
            return Ok(input.clone());
        }
        let input = xa11y::input_sim().map_err(StepError::failed)?;
        // The compositor sees a new virtual keyboard a moment after it exists. This runs on the
        // blocking pool (every step that sends keys does), so waiting here holds no runtime thread.
        std::thread::sleep(NEW_KEYBOARD_SETTLE);
        *slot = Some(input.clone());
        Ok(input)
    }

    /// The provider a step resolves its target in.
    pub(crate) fn provider(&self) -> Result<Arc<dyn Provider>, StepError> {
        match &self.inner.provider {
            Some(p) => Ok(Arc::clone(p)),
            None => xa11y::provider().map_err(StepError::failed),
        }
    }
}

impl Driver for A11yDriver {
    type Run = ();

    /// The hooks the server's middleware calls for a request that names this driver. They hold the
    /// driver's state weakly.
    fn coord_hooks(&self) -> Option<DriverHooks> {
        let inner: Weak<Inner> = Arc::downgrade(&self.inner);
        let turn_inner = inner.clone();
        let result_inner = inner.clone();
        let turn: StepTurn = Arc::new(move |run_cxt| {
            let inner = turn_inner.clone();
            Box::pin(async move {
                match inner.upgrade() {
                    Some(inner) => A11yDriver { inner }.step_turn(run_cxt).await,
                    None => Ok(()),
                }
            })
        });
        let progress: ReportProgress = Arc::new(move |progress, msg| {
            if let Some(inner) = inner.upgrade() {
                A11yDriver { inner }.report_progress(progress, msg);
            }
        });
        let result: CompleteStepHook = Arc::new(move |run_cxt, result| {
            if let Some(inner) = result_inner.upgrade() {
                A11yDriver { inner }.complete_step(run_cxt, result);
            }
        });
        Some(
            DriverHooks::new(self.id(), turn)
                .with_tool_prefix("a11y")
                .with_report_progress(progress)
                .with_complete_step(result),
        )
    }

    fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>> {
        self.inner.plan_runs.get_plan(plan_id)
    }

    fn get_plan_rev(&self, plan_id: &str, rev: u64) -> Option<Arc<dyn Plan>> {
        self.inner.plan_runs.get_plan_rev(plan_id, rev)
    }

    fn plan_revs(&self, plan_id: &str) -> Vec<u64> {
        self.inner.plan_runs.plan_revs(plan_id)
    }

    fn get_run(&self, run_id: &str) -> Option<Arc<Run>> {
        self.inner.plan_runs.get_run(run_id)
    }

    fn add_plan(&self, plan: Arc<dyn Plan>) -> Result<(), DriverPlanError> {
        Ok(self.inner.plan_runs.add_plan(plan)?)
    }

    fn add_run(&self, run: Run) -> Result<String, DriverPlanError> {
        self.inner.plan_runs.submit_run(run)
    }

    fn id(&self) -> &str {
        "xa11y"
    }

    fn descr(&self) -> &str {
        ""
    }

    /// Waits until [`Driver::run_step`] released the step the `run_cxt` names (its key in
    /// `step_start`), however long that takes, or until the step is known never to run: it was
    /// skipped, a branch above it was not taken, or the run is over ([`Run::dead_reason`]); then the
    /// call is rejected with that reason. Returns at once for a call without a `run_cxt` or with one
    /// that does not parse. A run this driver does not have yet is waited for, up to
    /// [`RUN_APPEARS_WITHIN`], then the call goes through uncoordinated.
    async fn step_turn(&self, run_cxt: Option<serde_json::Value>) -> Result<(), String> {
        let Some(key) = step_key(run_cxt.as_ref()) else {
            return Ok(());
        };
        let run = match self.get_run(&key.1) {
            Some(run) => run,
            None => match self
                .inner
                .plan_runs
                .wait_run(&key.1, RUN_APPEARS_WITHIN)
                .await
            {
                Ok(run) => run,
                Err(_) => return Ok(()),
            },
        };
        tokio::select! {
            // `Duration::MAX` never runs out: no deadline can be made from it.
            _ = self.inner.step_start.wait(&key, Duration::MAX) => Ok(()),
            reason = run.wait_dead(&key.2) => Err(reason),
        }
    }

    fn init_run(&self, run_id: &str) {
        self.inner
            .engines
            .insert(run_id.to_string(), Arc::new(CelSeqEngine::default()));
    }

    fn deinit_run(&self, run_id: &str) {
        self.inner.engines.remove(run_id);
    }

    fn pre_delay_setting(&self) -> Option<u64> {
        self.inner.pre_delay_ms
    }

    fn post_delay_setting(&self) -> Option<u64> {
        self.inner.post_delay_ms
    }

    fn set_vars(&self, run_id: &str, results: Arc<VarMap>) {
        if let Some(engine) = self.engine(run_id) {
            engine.set_vars(results);
        }
    }

    fn eval_expr(
        &self,
        run_id: &str,
        expr: &hf_core::Expr,
    ) -> Result<serde_json::Value, StepError> {
        self.engine(run_id)
            .ok_or_else(|| StepError::BadArgs(format!("run {run_id} has no engine")))?
            .eval(expr)
    }

    /// Lets the step's tool call through (adds its key to `step_start`, which `step_turn` waits
    /// for), then waits for the tool's result ([`Driver::complete_step`] adds it to `tool_results`).
    ///
    /// # Errors
    /// `BadArgs` for a run without an id; `Failed` with the tool's error.
    async fn run_step(&self, run: &Run, step_id: &str) -> Result<ToolResult, StepError> {
        let key = run_step_key(run, step_id)
            .ok_or_else(|| StepError::BadArgs("the run has no id".into()))?;
        self.inner.step_start.insert(key.clone(), SystemTime::now());
        let end = self.inner.tool_results.wait(&key, Duration::MAX).await;
        self.inner.tool_results.remove(&key);
        self.inner.step_start.remove(&key);
        match end {
            Ok(Ok(result)) => Ok(result),
            Ok(Err(message)) => Err(StepError::failed(std::io::Error::other(message))),
            Err(e) => Err(StepError::failed(e)),
        }
    }

    /// Records a step's tool result on its run ([`Run::complete`], from the release to now) and
    /// adds it to `tool_results`, which unlocks [`Driver::run_step`].
    fn complete_step(
        &self,
        run_cxt: Option<serde_json::Value>,
        result: Result<serde_json::Value, String>,
    ) {
        let Some(key) = step_key(run_cxt.as_ref()) else {
            return;
        };
        let now = SystemTime::now();
        let end = match result {
            Ok(value) => {
                if let Some(run) = self.get_run(&key.1) {
                    let start = self.inner.step_start.get(&key).unwrap_or(now);
                    run.complete(&key.2, start, now, value.clone());
                }
                Ok(ToolResult::new(value, now))
            }
            Err(message) => Err(message),
        };
        self.inner.tool_results.insert(key, end);
    }

    fn steps(&self) -> &StepSet<()> {
        static OPS: OnceLock<StepSet<()>> = OnceLock::new();
        OPS.get_or_init(|| StepSet::new(DESCRIPTION))
    }

    fn start_run(&self) -> DriverRunContext<()> {
        DriverRunContext::empty()
    }

    /// Asks the human once before a plan that acts (see [`human::approve_plan`]), waiting at most
    /// [`A11yDriver::approval_timeout`]; no answer counts as No. The steps are
    /// told apart by [`Driver::steps`], so this asks nothing until the steps are registered there.
    async fn begin_plan(
        &self,
        _ctx: &DriverRunContext<()>,
        calls: &[Call],
        mode: ApprovalMode,
    ) -> Result<(), StepError> {
        human::approve_plan(self.steps(), calls, mode, self.approval_timeout()).await
    }

    fn sequence_approval(&self) -> ApprovalMode {
        self.inner.sequence_approval
    }

    // `before_call` and `end_plan` are the trait's: they do nothing yet.
}

fn make_a11y(settings: &hf_config::Settings) -> Box<dyn hf_driver::ErasedDriver> {
    Box::new(A11yDriver::from_settings(settings))
}

#[hf_driver::linkme::distributed_slice(hf_driver::DRIVERS)]
#[linkme(crate = hf_driver::linkme)]
static A11Y: hf_driver::DriverEntry = hf_driver::DriverEntry {
    name: "a11y",
    make: make_a11y,
};

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
