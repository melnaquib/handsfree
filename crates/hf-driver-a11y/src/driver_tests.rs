#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[tokio::test]
async fn blocking_gives_back_what_the_closure_gives() {
    assert_eq!(blocking(|| Ok(7)).await.unwrap(), 7);
    let err = blocking(|| Err::<(), _>(StepError::BadArgs("x".into())))
        .await
        .unwrap_err();
    assert!(matches!(err, StepError::BadArgs(_)));
}

#[tokio::test]
async fn a_panic_in_a_blocking_body_is_a_step_error() {
    let err = blocking(|| -> Result<(), StepError> { panic!("the desktop call blew up") })
        .await
        .unwrap_err();
    assert!(matches!(err, StepError::Failed(_)), "{err}");
}

#[tokio::test]
async fn a_blocking_body_does_not_hold_the_only_runtime_thread() {
    let slow = blocking(|| {
        std::thread::sleep(Duration::from_millis(150));
        Ok(1)
    });
    let ticker = async {
        for _ in 0..3 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        3
    };
    let (answer, ticks) = tokio::join!(slow, ticker);
    assert_eq!((answer.unwrap(), ticks), (1, 3));
}

#[tokio::test]
async fn begin_plan_keeps_the_timeout_and_asks_nothing_without_registered_steps() {
    let d = A11yDriver::with_approval(ApprovalMode::AtStart, Duration::from_secs(30));
    assert_eq!(d.approval_timeout(), Duration::from_secs(30));
    // No step is registered in the driver's step set, so no call counts as an act step and nothing
    // is asked: the timeout path itself is covered in hf-driver (`human_timeout`).
    let calls = [Call {
        step: "click".into(),
        target: None,
        args: serde_json::Value::Null,
    }];
    d.begin_plan(&d.start_run(), &calls, ApprovalMode::AtStart)
        .await
        .unwrap();
}

#[tokio::test]
async fn add_plan_and_add_run_use_the_plan_store_and_do_run_is_empty() {
    let d = A11yDriver::default();
    d.add_plan(Arc::new(hf_driver::SequencePlan::new("p")))
        .unwrap();
    assert!(d
        .add_plan(Arc::new(hf_driver::SequencePlan::new("p")))
        .is_err());
    let id = d.add_run(Run::new("p", 1)).unwrap();
    assert!(d.get_run(&id).is_some());
    assert!(d.add_run(Run::new("q", 1)).is_err());
    assert_eq!(d.do_run(&id).await, Ok(()));
}
