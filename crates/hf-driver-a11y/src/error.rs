//! Errors of the accessibility driver.

use thiserror::Error;

/// A selector that could not be parsed; `pos` is a byte offset into the selector text.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("selector error at {pos}: {message}")]
pub struct SelectorError {
    pub pos: usize,
    pub message: String,
}

/// Everything a read can fail with.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum A11yError {
    /// No accessibility service or no display.
    #[error("accessibility unavailable: {0}")]
    Unavailable(String),
    /// The backend cannot do this on this platform.
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    /// The id does not name anything (any more).
    #[error("unknown id: {0}")]
    UnknownId(String),
    /// The id belongs to an older snapshot generation.
    #[error("stale id {id}: generation {generation}, current {current}")]
    StaleId {
        id: String,
        generation: u64,
        current: u64,
    },
    #[error(transparent)]
    BadSelector(#[from] SelectorError),
    #[error("backend error: {0}")]
    Backend(String),
}
