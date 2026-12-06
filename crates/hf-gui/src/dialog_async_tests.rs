#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[tokio::test]
async fn an_answer_is_returned_with_or_without_a_timeout() {
    assert_eq!(wait_async(|| 7, None).await, Some(7));
    assert_eq!(
        wait_async(|| 7, Some(Duration::from_secs(5))).await,
        Some(7)
    );
}

#[tokio::test]
async fn nobody_answering_is_none_and_the_late_answer_is_ignored() {
    let (done_tx, done_rx) = mpsc::channel();
    let slow = move || {
        thread::sleep(Duration::from_millis(200));
        // The receiver is gone by now: sending must not panic the box thread.
        let _ = done_tx.send(());
        MessageDialogResult::Yes
    };
    assert_eq!(
        wait_async(slow, Some(Duration::from_millis(20))).await,
        None
    );
    // The box thread still finishes without a panic.
    assert!(done_rx.recv_timeout(Duration::from_secs(5)).is_ok());
}

#[tokio::test]
async fn a_box_thread_that_panics_is_none() {
    let boom = || -> u8 { panic!("the box failed") };
    assert_eq!(wait_async(boom, Some(Duration::from_secs(5))).await, None);
    assert_eq!(wait_async(boom, None).await, None);
}

#[tokio::test]
async fn waiting_does_not_hold_the_runtime() {
    // One thread: while the box thread sleeps, another future of the same runtime makes progress.
    let slow = || {
        thread::sleep(Duration::from_millis(150));
        1
    };
    let ticker = async {
        let mut ticks = 0;
        while ticks < 3 {
            tokio::time::sleep(Duration::from_millis(5)).await;
            ticks += 1;
        }
        ticks
    };
    let (answer, ticks) = tokio::join!(wait_async(slow, None), ticker);
    assert_eq!((answer, ticks), (Some(1), 3));
}

#[test]
fn the_async_functions_have_the_documented_shape() {
    fn returns<F, T>(_: F)
    where
        F: std::future::Future<Output = T>,
    {
    }
    // Never polled: a box would open.
    returns::<_, Option<MessageDialogResult>>(ask_async(
        "t",
        "m",
        MessageLevel::Info,
        MessageButtons::Ok,
        None,
    ));
    returns::<_, bool>(confirm_async("t", "m", MessageLevel::Warning, None));
}
