//! Small helpers for the steps.

mod wait_map;

use std::future::Future;

use tokio::runtime::Handle;
use tokio::task::block_in_place;

pub use wait_map::{WaitError, WaitMap};

/// Runs a future to its end from a synchronous function that is itself running on a thread of the
/// multi-thread tokio runtime, and gives back what the future gives.
///
/// # Panics
/// Outside a tokio runtime (the GUI thread, for one: use that runtime's `Handle::block_on`
/// there), and on a current-thread runtime (`#[tokio::test]` is one unless
/// `flavor = "multi_thread"` is given).
pub fn sync_block_on<F: Future>(future: F) -> F::Output {
    block_in_place(|| Handle::current().block_on(future))
}

#[cfg(test)]
#[path = "utils_tests.rs"]
mod tests;
