//! The input and output structs of the act steps: each step takes one `<Step>StepInput` and
//! returns a `<Step>StepOutput`. The steps are in `steps.rs`.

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
}

/// Output of `focus`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FocusStepOutput {
    pub dispatched: bool,
    /// What did it: `window_manager` (the Shell extension) or `accessibility`.
    pub via: String,
}

/// Input of `close_window`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct CloseWindowStepInput {
    /// The window to close. The app may ask to save, so the result never says the window is gone.
    pub window: Target,
}

/// Output of `close_window`: the request was delivered.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CloseWindowStepOutput {
    pub dispatched: bool,
    /// What did it: `window_manager` (the Shell extension) or `accessibility`.
    pub via: String,
}

/// Input of `invoke`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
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

/// Input of `press_key`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PressKeyStepInput {
    /// The key to tap, with any modifiers before it, joined by `+`: `enter`, `escape`, `tab`,
    /// `ctrl+l`, `shift+tab`, `alt+left`, `f5`, `a`. Names: enter, escape, backspace, tab, space,
    /// delete, insert, up, down, left, right, home, end, pageup, pagedown, f1 to f24; any other
    /// key is one character. The focused element gets it.
    pub key: String,
}

/// Output of `press_key`: the key was sent.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PressKeyStepOutput {
    pub dispatched: bool,
}

/// Input of `type_keys`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TypeKeysStepInput {
    /// The text to type, as key presses, into whatever has the keyboard focus. It is never
    /// logged.
    pub text: String,
}

/// Output of `type_keys`: the keys were sent.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TypeKeysStepOutput {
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
    /// Environment variables to add to its environment, name to value. A Chromium browser needs
    /// `{"ACCESSIBILITY_ENABLED": "1"}` besides `--force-renderer-accessibility` before it exposes
    /// a page to accessibility.
    pub env: Option<std::collections::BTreeMap<String, String>>,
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
}

/// Output of `user_notify`.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UserNotifyStepOutput {
    pub acknowledged: bool,
}

/// Input of `run_end`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RunEndStepInput {
    /// Whether the run reached its goal. Leave out to end it without saying.
    pub success: Option<bool>,
}

/// Output of `run_end`.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RunEndStepOutput {
    /// False if the run had already ended; the first end stays.
    pub ended: bool,
}

/// Input of `clipboard_copy`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ClipboardCopyStepInput {
    /// The text to put on the clipboard, at most 1 MiB. It is never logged.
    pub text: String,
}

/// Output of `clipboard_copy`: the clipboard was set.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ClipboardCopyStepOutput {
    pub dispatched: bool,
}

/// Input of `clipboard_paste`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ClipboardPasteStepInput {
    /// The text to paste, at most 1 MiB. It is never logged.
    pub text: String,
    /// The paste chord, such as `ctrl+v` (the default) or `ctrl+shift+v` for terminals.
    pub chord: Option<String>,
}

/// Output of `clipboard_paste`.
#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ClipboardPasteStepOutput {
    /// The paste chord was sent. Whether the app took the text is not known.
    pub dispatched: bool,
    /// The previous clipboard text was written back.
    pub restored: bool,
}
