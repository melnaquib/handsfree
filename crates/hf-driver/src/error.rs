//! Errors of the shared driver machinery.

use thiserror::Error;

/// What a step can fail with. A driver's own errors travel in [`StepError::Failed`] and can be
/// recovered with `downcast_ref`.
#[derive(Debug, Error)]
pub enum StepError {
    /// The driver has no step of this name.
    #[error("unknown step: {0}")]
    UnknownStep(String),
    /// The arguments do not fit the step.
    #[error("bad arguments: {0}")]
    BadArgs(String),
    /// The step needs a target and none was given.
    #[error("the step needs a target")]
    MissingTarget,
    /// The target is not a valid id.
    #[error("bad target: {0}")]
    BadTarget(String),
    /// The step needs the run context and was called without one.
    #[error("the step needs a run context")]
    NoContext,
    /// The driver does not do this (a discovery call it does not override, for example).
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    /// The human did not approve (or nobody could be asked): the plan or step does not run.
    #[error("denied: {0}")]
    Denied(String),
    /// The driver's own error.
    #[error(transparent)]
    Failed(Box<dyn std::error::Error + Send + Sync>),
}

impl StepError {
    /// Wraps a driver's own error.
    pub fn failed(e: impl std::error::Error + Send + Sync + 'static) -> Self {
        StepError::Failed(Box::new(e))
    }
}

/// pmcp wants a tool's error to convert into its own: a bad argument is an invalid-params error,
/// anything else an internal one.
impl From<StepError> for pmcp::Error {
    fn from(e: StepError) -> Self {
        match e {
            StepError::BadArgs(_) | StepError::MissingTarget | StepError::BadTarget(_) => {
                pmcp::Error::invalid_params(e.to_string())
            }
            _ => pmcp::Error::internal(e.to_string()),
        }
    }
}

/// The result of a step: JSON, as the plan gets it.
pub type StepResult = Result<serde_json::Value, StepError>;

/// A driver was put together wrongly.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BuildError {
    /// One name is registered twice, in the same map or in both (read and act steps share names).
    #[error("step {0} is registered twice")]
    DuplicateStep(&'static str),
}
