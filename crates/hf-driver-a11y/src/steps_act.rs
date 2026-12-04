//! The act steps: associated functions of [`A11yDriver`] that change something. Each takes one
//! `<Step>StepInput` and returns a `<Step>StepOutput`.

use std::process::{Command, Stdio};

use hf_driver::{driver, step_act, step_act_input, step_act_output, StepError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use xa11y::Role;

use crate::driver::A11yDriver;
use crate::target::Target;

/// Accessibility actions tried, in order, when a click is requested.
const CLICK_ACTIONS: [&str; 4] = ["press", "click", "toggle", "activate"];

/// Input of `focus`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct FocusStepInput {
    /// A window (brought to the front) or a node.
    pub target: Target,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct CloseWindowStepInput {
    /// The window to close. The app may ask to save, so the result never says the window is gone.
    pub window: Target,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct InvokeStepInput {
    /// The node to act on.
    pub node: Target,
    /// The accessibility action to perform.
    pub name: String,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct ClickStepInput {
    /// The node to click. The accessibility actions that mean "click" are tried in order.
    pub node: Target,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct SetValueStepInput {
    /// The node to set.
    pub node: Target,
    /// The new value.
    pub value: String,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct TypeTextStepInput {
    /// The node to type into.
    pub node: Target,
    /// The text to type.
    pub text: String,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct LaunchProgramStepInput {
    /// The program to start, directly, with no shell.
    pub program: String,
    /// Its arguments.
    pub args: Option<Vec<String>>,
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
#[schemars(transform = ::hf_core::add_run_cxt)]
pub struct OpenTargetStepInput {
    /// A file or URL for the default handler.
    pub target: String,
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

#[driver]
impl A11yDriver {
    /// Asks the human a Yes/No question and waits.
    #[step_act(plan(human_ix = "wait"))]
    pub fn user_confirm(
        &self,
        input: UserConfirmStepInput,
    ) -> Result<UserConfirmStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("user_confirm"))
    }

    /// Tells the human something and waits for OK.
    #[step_act(plan(human_ix = "notify"))]
    pub fn user_notify(
        &self,
        input: UserNotifyStepInput,
    ) -> Result<UserNotifyStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("user_notify"))
    }

    /// Brings a window to the front, or focuses a node.
    #[step_act]
    pub fn focus(&self, input: FocusStepInput) -> Result<FocusStepOutput, StepError> {
        let el = input.target.element()?;
        if el.data().role == Role::Window {
            el.activate()
        } else {
            el.focus()
        }
        .map_err(StepError::failed)?;
        Ok(FocusStepOutput { dispatched: true })
    }

    /// Closes a window. The app may ask to save, so the result never says the window is gone.
    #[step_act]
    pub fn close_window(
        &self,
        input: CloseWindowStepInput,
    ) -> Result<CloseWindowStepOutput, StepError> {
        input.window.element()?.close().map_err(StepError::failed)?;
        Ok(CloseWindowStepOutput { dispatched: true })
    }

    /// Performs an accessibility action on a node.
    #[step_act]
    pub fn invoke(&self, input: InvokeStepInput) -> Result<InvokeStepOutput, StepError> {
        input
            .node
            .element()?
            .perform_action(&input.name)
            .map_err(StepError::failed)?;
        Ok(InvokeStepOutput { dispatched: true })
    }

    /// Tries the accessibility actions that mean "click".
    #[step_act]
    pub fn click(&self, input: ClickStepInput) -> Result<ClickStepOutput, StepError> {
        let el = input.node.element()?;
        let name = CLICK_ACTIONS
            .iter()
            .find(|a| el.data().actions.iter().any(|x| x == *a))
            .ok_or_else(|| StepError::BadArgs("the node has no action to click".into()))?;
        el.perform_action(name).map_err(StepError::failed)?;
        Ok(ClickStepOutput { dispatched: true })
    }

    /// Sets the value of a node.
    #[step_act]
    pub fn set_value(&self, input: SetValueStepInput) -> Result<SetValueStepOutput, StepError> {
        input
            .node
            .element()?
            .set_value(&input.value)
            .map_err(StepError::failed)?;
        Ok(SetValueStepOutput { dispatched: true })
    }

    /// Types text into a node.
    #[step_act]
    pub fn type_text(&self, input: TypeTextStepInput) -> Result<TypeTextStepOutput, StepError> {
        input
            .node
            .element()?
            .type_text(&input.text)
            .map_err(StepError::failed)?;
        Ok(TypeTextStepOutput { dispatched: true })
    }

    /// Starts a program directly, with no shell.
    #[step_act]
    pub fn launch_program(
        &self,
        input: LaunchProgramStepInput,
    ) -> Result<LaunchProgramStepOutput, StepError> {
        let mut child = Command::new(input.program)
            .args(input.args.unwrap_or_default())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(StepError::failed)?;
        let pid = child.id();
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(LaunchProgramStepOutput {
            dispatched: true,
            pid,
        })
    }

    /// Opens a file or URL with the default handler.
    #[step_act]
    pub fn open_target(
        &self,
        input: OpenTargetStepInput,
    ) -> Result<OpenTargetStepOutput, StepError> {
        opener::open(&input.target).map_err(StepError::failed)?;
        Ok(OpenTargetStepOutput { dispatched: true })
    }
}
