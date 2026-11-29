//! Generic act steps: they talk to the human.

use crate::{step_act, StepError, StepResult};

/// Asks the human a Yes/No question and waits. Args: `message`, `title`, `timeout_ms` (none =
/// wait for ever). Only a press of Yes is a yes.
#[step_act(plan(human_ix = "wait"))]
pub fn user_confirm(message: String, title: Option<String>, timeout_ms: Option<u64>) -> StepResult {
    let _ = (message, title, timeout_ms);
    Err(StepError::Unsupported("user_confirm"))
}

/// Tells the human something and waits for OK. Args: `message`, `title`, `timeout_ms`.
#[step_act(plan(human_ix = "notify"))]
pub fn user_notify(message: String, title: Option<String>, timeout_ms: Option<u64>) -> StepResult {
    let _ = (message, title, timeout_ms);
    Err(StepError::Unsupported("user_notify"))
}
