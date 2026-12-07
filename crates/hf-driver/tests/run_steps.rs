//! `step_turns`: the stream of the steps whose turn is next.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use hf_driver::{step_turns, Node, Plan, Run, SequencePlan, StepSpec};
use serde_json::json;
use tokio_stream::StreamExt;

fn plan(n: usize) -> Arc<dyn Plan> {
    let steps = (1..=n)
        .map(|i| {
            Node::Step(StepSpec {
                title: i.to_string(),
                ..StepSpec::default()
            })
        })
        .collect();
    Arc::new(SequencePlan::new("p").with_nodes(steps))
}

fn done(run: &Run, id: &str) {
    let t = SystemTime::UNIX_EPOCH;
    run.complete(id, t, t, json!(null));
}

async fn next(
    s: &mut (impl tokio_stream::Stream<Item = Vec<String>> + Unpin),
) -> Option<Vec<String>> {
    tokio::time::timeout(Duration::from_secs(5), s.next())
        .await
        .expect("the stream stalled")
}

#[tokio::test]
async fn each_turn_is_yielded_after_the_last_one_finished() {
    let run = Arc::new(Run::new("p", 1));
    let mut s = Box::pin(step_turns(Arc::clone(&run), plan(3)));
    assert_eq!(next(&mut s).await, Some(vec!["1".into()]));
    done(&run, "1");
    assert_eq!(next(&mut s).await, Some(vec!["2".into()]));
    // A skipped step also lets the run on.
    run.skip("2", "pre-condition failed");
    assert_eq!(next(&mut s).await, Some(vec!["3".into()]));
    done(&run, "3");
    assert_eq!(next(&mut s).await, None);
}

#[tokio::test]
async fn it_waits_for_a_step_finished_from_another_task() {
    let run = Arc::new(Run::new("p", 1));
    let mut s = Box::pin(step_turns(Arc::clone(&run), plan(2)));
    assert_eq!(next(&mut s).await, Some(vec!["1".into()]));
    let r = Arc::clone(&run);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        done(&r, "1");
    });
    assert_eq!(next(&mut s).await, Some(vec!["2".into()]));
}

#[tokio::test]
async fn an_ended_run_ends_the_stream() {
    let run = Arc::new(Run::new("p", 1));
    let mut s = Box::pin(step_turns(Arc::clone(&run), plan(3)));
    assert_eq!(next(&mut s).await, Some(vec!["1".into()]));
    // The caller never finishes step 1; ending the run wakes the stream and ends it.
    let r = Arc::clone(&run);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        r.fail("1", "boom");
    });
    assert_eq!(next(&mut s).await, None);
}

#[tokio::test]
async fn an_empty_plan_and_an_already_ended_run_give_nothing() {
    let mut s = Box::pin(step_turns(Arc::new(Run::new("p", 1)), plan(0)));
    assert_eq!(next(&mut s).await, None);
    let run = Arc::new(Run::new("p", 1));
    run.end("run_end", Some(true));
    let mut s = Box::pin(step_turns(run, plan(3)));
    assert_eq!(next(&mut s).await, None);
}
