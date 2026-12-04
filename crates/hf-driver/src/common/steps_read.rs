//! Common read steps: they change nothing on the desktop. Each takes one `<Step>StepInput` and
//! returns a `<Step>StepOutput`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{step_read, step_read_input, step_read_output, StepError};

/// Input of `call_llm`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct CallLlmStepInput {
    /// The prompt.
    pub prompt: String,
    /// Overrides the configured model.
    pub model: Option<String>,
}

/// Output of `call_llm`.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CallLlmStepOutput {
    /// The model's answer.
    pub text: String,
}

/// Input of `call_jev`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct CallJevStepInput {
    /// The input.
    pub input: String,
    /// Overrides the configured model.
    pub model: Option<String>,
}

/// Output of `call_jev`.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CallJevStepOutput {
    /// The endpoint's answer.
    pub text: String,
}

/// Asks the configured `llm` endpoint (see the `llm` settings).
#[step_read]
pub fn call_llm(input: CallLlmStepInput) -> Result<CallLlmStepOutput, StepError> {
    let _ = input;
    Err(StepError::Unsupported("call_llm"))
}

/// Asks the configured `jev` endpoint (see the `jev` settings).
#[step_read]
pub fn call_jev(input: CallJevStepInput) -> Result<CallJevStepOutput, StepError> {
    let _ = input;
    Err(StepError::Unsupported("call_jev"))
}
