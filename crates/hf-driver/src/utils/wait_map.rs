//! [`WaitMap`]: a map whose reader can wait for a key that is not there yet.
//!
//! One `tokio::sync::watch` channel per key. A waiter and the writer meet in the key's slot,
//! whichever arrives first creates it, so a waiter that comes late sees the value at once, and
//! several waiters can wait on one key. Writing a key wakes only the waiters of that key.
//! A slot lives until [`WaitMap::remove`] or until the map is dropped.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::watch;

/// Why a wait gave up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitError {
    /// The time ran out before the key got a value.
    Timeout,
    /// The key was removed while waiting.
    Removed,
}

impl fmt::Display for WaitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WaitError::Timeout => f.write_str("timed out waiting for the key"),
            WaitError::Removed => f.write_str("the key was removed while waiting"),
        }
    }
}

impl std::error::Error for WaitError {}

/// A map you can wait on. Values are cloned out, so keep them cheap (an `Arc`, say).
pub struct WaitMap<K, V> {
    slots: Mutex<HashMap<K, watch::Sender<Option<V>>>>,
}

impl<K, V> Default for WaitMap<K, V> {
    fn default() -> Self {
        Self {
            slots: Mutex::default(),
        }
    }
}

impl<K, V> fmt::Debug for WaitMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WaitMap").finish_non_exhaustive()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> WaitMap<K, V> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<K, watch::Sender<Option<V>>>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sets the value of `key` and wakes everyone waiting for it. A value already there is
    /// replaced (waiters that already saw the old one are not woken again with it).
    pub fn insert(&self, key: K, value: V) {
        self.lock()
            .entry(key)
            .or_insert_with(|| watch::channel(None).0)
            .send_replace(Some(value));
    }

    /// The value of `key` now, without waiting.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<V> {
        self.lock().get(key).and_then(|tx| tx.borrow().clone())
    }

    /// Removes `key`, returning its value. Anyone still waiting for it gets
    /// [`WaitError::Removed`].
    pub fn remove(&self, key: &K) -> Option<V> {
        self.lock().remove(key).and_then(|tx| tx.borrow().clone())
    }

    /// The number of keys that have a value.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock()
            .values()
            .filter(|tx| tx.borrow().is_some())
            .count()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Waits for `key` to have a value, for at most `max`. A key that has one returns at once.
    ///
    /// # Errors
    /// [`WaitError::Timeout`] when `max` passes first, [`WaitError::Removed`] when the key is
    /// removed meanwhile.
    pub async fn wait(&self, key: &K, max: Duration) -> Result<V, WaitError> {
        let mut rx = self
            .lock()
            .entry(key.clone())
            .or_insert_with(|| watch::channel(None).0)
            .subscribe();
        // The lock is released here, it is never held across an await.
        let outcome = tokio::time::timeout(max, rx.wait_for(Option::is_some)).await;
        match outcome {
            Err(_) => Err(WaitError::Timeout),
            Ok(Err(_)) => Err(WaitError::Removed),
            Ok(Ok(v)) => v.clone().ok_or(WaitError::Removed),
        }
    }
}

#[cfg(test)]
#[path = "wait_map_tests.rs"]
mod tests;
