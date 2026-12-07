//! The driver. Its steps are not registered yet.

use std::fmt;
use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;

use crate::clipboard::ClipboardPort;
use hf_driver::{
    human, ApprovalMode, Call, Driver, DriverHooks, DriverPlanError, DriverRunContext, Plan,
    PlanRuns, ReportProgress, Run, StepError, StepSet, StepTurn,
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

/// How long `step_turn` takes, for now.
const STEP_TURN_DELAY: Duration = Duration::from_secs(5);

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
    clipboard: ClipboardPort,
    /// How a sequence is approved unless a call asks for stricter.
    sequence_approval: ApprovalMode,
    /// How long the host waits for the human to answer an approval request.
    approval_timeout: Duration,
}

impl Default for Inner {
    fn default() -> Self {
        Inner {
            plan_runs: PlanRuns::default(),
            provider: None,
            clipboard: ClipboardPort::default(),
            sequence_approval: ApprovalMode::default(),
            approval_timeout: DEFAULT_APPROVAL_TIMEOUT,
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

    /// How long the host waits for the human to answer an approval request.
    #[must_use]
    pub fn approval_timeout(&self) -> Duration {
        self.inner.approval_timeout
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
                ..Inner::default()
            }),
        }
    }

    /// The plans and runs this driver knows, by id.
    #[must_use]
    pub fn plan_runs(&self) -> &PlanRuns {
        &self.inner.plan_runs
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
        let turn: StepTurn = Arc::new(move |run_cxt| {
            let inner = turn_inner.clone();
            Box::pin(async move {
                if let Some(inner) = inner.upgrade() {
                    A11yDriver { inner }.step_turn(run_cxt).await;
                }
            })
        });
        let progress: ReportProgress = Arc::new(move |progress, msg| {
            if let Some(inner) = inner.upgrade() {
                A11yDriver { inner }.report_progress(progress, msg);
            }
        });
        Some(DriverHooks::new(self.id(), turn).with_report_progress(progress))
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

    /// Returns after [`STEP_TURN_DELAY`], whatever the run context.
    async fn step_turn(&self, run_cxt: Option<serde_json::Value>) {
        let _ = run_cxt;
        tokio::time::sleep(STEP_TURN_DELAY).await;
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

fn make_a11y() -> Box<dyn hf_driver::ErasedDriver> {
    Box::new(A11yDriver::default())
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
