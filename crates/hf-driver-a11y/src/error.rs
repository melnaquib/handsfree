//! Errors of the accessibility driver.

use thiserror::Error;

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
    /// xa11y rejected the selector; the text is xa11y's own message.
    #[error("selector: {0}")]
    Selector(String),
    #[error("backend error: {0}")]
    Backend(String),
}

impl From<xa11y::Error> for A11yError {
    fn from(e: xa11y::Error) -> Self {
        match e {
            xa11y::Error::PermissionDenied { instructions } => A11yError::Unavailable(instructions),
            xa11y::Error::AccessibilityNotEnabled { app, instructions } => {
                A11yError::Unavailable(format!("{app}: {instructions}"))
            }
            xa11y::Error::ElementStale { element, .. } => A11yError::UnknownId(element),
            xa11y::Error::InvalidSelector { .. } => A11yError::Selector(e.to_string()),
            other => A11yError::Backend(other.to_string()),
        }
    }
}
