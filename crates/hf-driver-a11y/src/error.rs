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

/// Everything an action can fail with. Nothing was sent unless the variant says so.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ActionError {
    /// Policy says never.
    #[error("denied by policy")]
    Denied,
    /// Policy needs approval and none was granted.
    #[error("approval needed and not granted")]
    NeedsApproval,
    /// The human did not answer in time.
    #[error("approval timed out")]
    TimedOut,
    /// The id belongs to an older snapshot generation.
    #[error("stale id: {0}")]
    Stale(String),
    /// The node is owned by a window other than the expected one.
    #[error("foreign id: {0}")]
    Foreign(String),
    /// The platform could not confirm a precondition (for example focus); nothing was sent.
    #[error("unverified: {0}")]
    Unverified(String),
    /// The request is not allowed (over cap, no accessible action, empty program, ...).
    #[error("refused: {0}")]
    Refused(String),
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    #[error(transparent)]
    A11y(#[from] A11yError),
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

impl From<xa11y::Error> for ActionError {
    fn from(e: xa11y::Error) -> Self {
        match e {
            xa11y::Error::ActionNotSupported { .. } | xa11y::Error::Unsupported { .. } => {
                ActionError::Unsupported("the element or platform does not support this action")
            }
            other => ActionError::A11y(A11yError::from(other)),
        }
    }
}
