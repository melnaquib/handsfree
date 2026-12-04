//! The input and output structs of the act steps: each step takes one `<Step>StepInput` and
//! returns a `<Step>StepOutput`. The steps are in `steps.rs`.

use hf_core::RunContext;
use hf_driver::{step_act_input, step_act_output};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::target::Target;

/// Input of `focus`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct FocusStepInput {
    /// A window (brought to the front) or a node.
    pub target: Target,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `focus`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FocusStepOutput {
    pub dispatched: bool,
}

/// Input of `close_window`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct CloseWindowStepInput {
    /// The window to close. The app may ask to save, so the result never says the window is gone.
    pub window: Target,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `close_window`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CloseWindowStepOutput {
    pub dispatched: bool,
}

/// Input of `invoke`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct InvokeStepInput {
    /// The node to act on.
    pub node: Target,
    /// The accessibility action to perform.
    pub name: String,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `invoke`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct InvokeStepOutput {
    pub dispatched: bool,
}

/// Input of `click`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ClickStepInput {
    /// The node to click. The accessibility actions that mean "click" are tried in order.
    pub node: Target,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `click`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ClickStepOutput {
    pub dispatched: bool,
}

/// Input of `set_value`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SetValueStepInput {
    /// The node to set.
    pub node: Target,
    /// The new value.
    pub value: String,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `set_value`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SetValueStepOutput {
    pub dispatched: bool,
}

/// Input of `type_text`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TypeTextStepInput {
    /// The node to type into.
    pub node: Target,
    /// The text to type.
    pub text: String,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `type_text`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TypeTextStepOutput {
    pub dispatched: bool,
}

/// Input of `launch_program`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct LaunchProgramStepInput {
    /// The program to start, directly, with no shell.
    pub program: String,
    /// Its arguments.
    pub args: Option<Vec<String>>,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `launch_program`: the program was started.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LaunchProgramStepOutput {
    pub dispatched: bool,
    /// The process id.
    pub pid: u32,
}

/// Input of `open_target`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct OpenTargetStepInput {
    /// A file or URL for the default handler.
    pub target: String,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `open_target`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OpenTargetStepOutput {
    pub dispatched: bool,
}

/// Input of `user_confirm`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct UserConfirmStepInput {
    /// The question.
    pub message: String,
    /// The title of the box.
    pub title: Option<String>,
    /// How long to wait; none waits for ever.
    pub timeout_ms: Option<u64>,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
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
pub struct UserNotifyStepInput {
    /// What to tell the human.
    pub message: String,
    /// The title of the box.
    pub title: Option<String>,
    /// How long to wait for OK.
    pub timeout_ms: Option<u64>,
    /// Only set when the step runs as part of a plan.
    pub run_cxt: Option<RunContext>,
}

/// Output of `user_notify`.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UserNotifyStepOutput {
    pub acknowledged: bool,
}
