//! Common act steps: they talk to the human. Each takes one `<Step>StepInput` and returns a
//! `<Step>StepOutput`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{step_act, step_act_input, step_act_output, StepError};

/// Input of `user_confirm`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct UserConfirmStepInput {
    /// The question.
    pub message: String,
    /// The title of the box.
    pub title: Option<String>,
    /// How long to wait; none waits for ever.
    pub timeout_ms: Option<u64>,
}

/// Output of `user_confirm`.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UserConfirmStepOutput {
    /// Only a press of Yes is a yes.
    pub confirmed: bool,
}

/// Input of `user_notify`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct UserNotifyStepInput {
    /// What to tell the human.
    pub message: String,
    /// The title of the box.
    pub title: Option<String>,
    /// How long to wait for OK.
    pub timeout_ms: Option<u64>,
}

/// Output of `user_notify`.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UserNotifyStepOutput {
    pub acknowledged: bool,
}

/// Asks the human a Yes/No question and waits.
#[step_act(plan(human_ix = "wait"))]
pub fn user_confirm(input: UserConfirmStepInput) -> Result<UserConfirmStepOutput, StepError> {
    let _ = input;
    Err(StepError::Unsupported("user_confirm"))
}

/// Tells the human something and waits for OK.
#[step_act(plan(human_ix = "notify"))]
pub fn user_notify(input: UserNotifyStepInput) -> Result<UserNotifyStepOutput, StepError> {
    let _ = input;
    Err(StepError::Unsupported("user_notify"))
}
