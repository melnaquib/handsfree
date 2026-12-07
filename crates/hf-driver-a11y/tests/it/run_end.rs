//! The `run_end` step: it ends the run its `run_cxt` names.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use pmcp::RequestHandlerExtra;
use std::sync::Arc;

use hf_core::RunContext;
use hf_driver::{Run, RunEnd, StepError};
use hf_driver_a11y::{A11yDriver, RunEndStepInput};

fn cxt(run_id: &str, step_id: &str) -> Option<RunContext> {
    Some(RunContext {
        driver_id: "xa11y".into(),
        plan_id: "p1".into(),
        run_id: run_id.into(),
        step_id: step_id.into(),
        args_overrides: None,
    })
}

#[tokio::test]
async fn run_end_sets_the_end_step_and_the_outcome() {
    let d = A11yDriver::default();
    let run = Arc::new(Run::new("p1", 1));
    d.plan_runs().add_run("r1", Arc::clone(&run));
    let out = d
        .run_end(
            RunEndStepInput {
                success: Some(true),
                run_cxt: cxt("r1", "s7"),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(out.ended);
    assert_eq!(run.end_step_id().as_deref(), Some("s7"));
    assert_eq!(run.ended(), Some(RunEnd::Success));
    let again = d
        .run_end(
            RunEndStepInput {
                success: Some(false),
                run_cxt: cxt("r1", "s8"),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(!again.ended);
    assert_eq!(run.end_step_id().as_deref(), Some("s7"));
}

#[tokio::test]
async fn run_end_needs_a_run_context_and_a_known_run() {
    let d = A11yDriver::default();
    let no_cxt = d
        .run_end(
            RunEndStepInput {
                success: None,
                run_cxt: None,
            },
            RequestHandlerExtra::default(),
        )
        .await;
    assert!(matches!(no_cxt, Err(StepError::NoContext)));
    let unknown = d
        .run_end(
            RunEndStepInput {
                success: None,
                run_cxt: cxt("nope", "s1"),
            },
            RequestHandlerExtra::default(),
        )
        .await;
    assert!(matches!(unknown, Err(StepError::BadArgs(_))));
}
