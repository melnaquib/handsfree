//! The steps of a run, as a stream: [`step_turns`].

use std::sync::Arc;

use async_stream::stream;
use futures_core::Stream;

use crate::{DriverPlanError, ErasedDriver, Plan, Run};

/// The steps whose turn is next, one `Vec` of step ids per turn, as the run goes on.
///
/// Each turn asks the plan ([`Plan::next_steps`]) what may go now and yields it. The stream then
/// waits until the caller has finished those steps (completed or skipped them in the run), or the
/// run has ended, and asks again. It ends when the plan has nothing more or the run is over.
/// Loops and branches are the plan's business: a plan that cannot go on ends the run.
pub fn step_turns(run: Arc<Run>, plan: Arc<dyn Plan>) -> impl Stream<Item = Vec<String>> + Send {
    stream! {
        loop {
            if run.ended().is_some() {
                break;
            }
            let ids = plan.next_steps(&run);
            if ids.is_empty() {
                break;
            }
            yield ids.clone();
            run.wait_until(|r| {
                r.ended().is_some() || {
                    let (done, skipped) = (r.completed(), r.skipped());
                    ids.iter().all(|id| done.contains_key(id) || skipped.contains_key(id))
                }
            })
            .await;
        }
    }
}

/// The steps whose turn is next in the run `run_id` of `driver`: finds the run and its plan
/// through the driver's `get_run` and `get_plan_rev`, then [`step_turns`]. The run lives in the
/// driver; this only looks it up.
///
/// # Errors
/// `UnknownRun` if the driver has no such run; `UnknownPlan` if it lacks the run's plan.
pub fn run_steps(
    driver: &dyn ErasedDriver,
    run_id: &str,
) -> Result<impl Stream<Item = Vec<String>> + Send, DriverPlanError> {
    let run = driver
        .get_run(run_id)
        .ok_or_else(|| DriverPlanError::UnknownRun(run_id.to_string()))?;
    let plan = driver
        .get_plan_rev(run.plan_id(), run.plan_rev())
        .ok_or_else(|| DriverPlanError::UnknownPlan {
            plan_id: run.plan_id().to_string(),
            rev: run.plan_rev(),
        })?;
    Ok(step_turns(run, plan))
}
