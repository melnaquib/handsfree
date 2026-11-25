//! Errors of the shared driver machinery.

use thiserror::Error;

/// What an op can fail with. A driver's own errors travel in [`OpError::Failed`] and can be
/// recovered with `downcast_ref`.
#[derive(Debug, Error)]
pub enum OpError {
    /// The driver has no op of this name.
    #[error("unknown op: {0}")]
    UnknownOp(String),
    /// The arguments do not fit the op.
    #[error("bad arguments: {0}")]
    BadArgs(String),
    /// The op needs a target and none was given.
    #[error("the op needs a target")]
    MissingTarget,
    /// The target is not a valid id.
    #[error("bad target: {0}")]
    BadTarget(String),
    /// The op needs the run context and was called without one.
    #[error("the op needs a run context")]
    NoContext,
    /// The driver does not do this (a discovery call it does not override, for example).
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    /// The driver's own error.
    #[error(transparent)]
    Failed(Box<dyn std::error::Error + Send + Sync>),
}

impl OpError {
    /// Wraps a driver's own error.
    pub fn failed(e: impl std::error::Error + Send + Sync + 'static) -> Self {
        OpError::Failed(Box::new(e))
    }
}

/// The result of an op: JSON, as the plan gets it.
pub type OpResult = Result<serde_json::Value, OpError>;

/// A driver was put together wrongly.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BuildError {
    /// One name is registered twice, in the same map or in both (read and act ops share names).
    #[error("op {0} is registered twice")]
    DuplicateOp(&'static str),
}
