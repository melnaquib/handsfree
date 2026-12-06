#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Arc;
use std::time::Duration;

use super::*;

const LONG: Duration = Duration::from_secs(5);

fn map() -> Arc<WaitMap<String, i32>> {
    Arc::new(WaitMap::new())
}

#[tokio::test]
async fn a_value_inserted_before_the_wait_is_returned_at_once() {
    let m = map();
    m.insert("a".into(), 1);
    assert_eq!(m.wait(&"a".into(), LONG).await, Ok(1));
}

#[tokio::test]
async fn a_wait_started_first_is_woken_by_the_insert() {
    let m = map();
    let waiter = {
        let m = Arc::clone(&m);
        tokio::spawn(async move { m.wait(&"a".into(), LONG).await })
    };
    tokio::task::yield_now().await;
    m.insert("a".into(), 7);
    assert_eq!(waiter.await.unwrap(), Ok(7));
}

#[tokio::test]
async fn two_waiters_on_one_key_both_get_the_value() {
    let m = map();
    let spawn =
        |m: Arc<WaitMap<String, i32>>| tokio::spawn(async move { m.wait(&"a".into(), LONG).await });
    let (w1, w2) = (spawn(Arc::clone(&m)), spawn(Arc::clone(&m)));
    tokio::task::yield_now().await;
    m.insert("a".into(), 3);
    assert_eq!(w1.await.unwrap(), Ok(3));
    assert_eq!(w2.await.unwrap(), Ok(3));
}

#[tokio::test]
async fn an_insert_of_another_key_does_not_end_the_wait() {
    let m = map();
    m.insert("b".into(), 1);
    assert_eq!(
        m.wait(&"a".into(), Duration::from_millis(30)).await,
        Err(WaitError::Timeout)
    );
}

#[tokio::test(start_paused = true)]
async fn the_wait_times_out() {
    let m = map();
    assert_eq!(m.wait(&"a".into(), LONG).await, Err(WaitError::Timeout));
}

#[tokio::test]
async fn removing_the_key_ends_the_wait() {
    let m = map();
    let waiter = {
        let m = Arc::clone(&m);
        tokio::spawn(async move { m.wait(&"a".into(), LONG).await })
    };
    tokio::task::yield_now().await;
    m.remove(&"a".into());
    assert_eq!(waiter.await.unwrap(), Err(WaitError::Removed));
}

#[test]
fn get_remove_and_len() {
    let m = WaitMap::<String, i32>::new();
    assert!(m.is_empty());
    m.insert("a".into(), 1);
    m.insert("a".into(), 2);
    assert_eq!(m.get(&"a".into()), Some(2));
    assert_eq!(m.len(), 1);
    assert_eq!(m.remove(&"a".into()), Some(2));
    assert_eq!(m.get(&"a".into()), None);
}
