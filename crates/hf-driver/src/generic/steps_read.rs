//! Generic read steps: they change nothing on the desktop.

use crate::{step_read, StepError, StepResult};

/// Asks the configured `llm` endpoint (see the `llm` settings). Args: `prompt`, `model`, which
/// overrides the configured one.
#[step_read]
pub fn call_llm(prompt: String, model: Option<String>) -> StepResult {
    let _ = (prompt, model);
    Err(StepError::Unsupported("call_llm"))
}

/// Asks the configured `jev` endpoint (see the `jev` settings). Args: `input`, `model`, which
/// overrides the configured one.
#[step_read]
pub fn call_jev(input: String, model: Option<String>) -> StepResult {
    let _ = (input, model);
    Err(StepError::Unsupported("call_jev"))
}
