//! The input and output structs of the read steps: each step takes one `<Step>StepInput` and
//! returns a `<Step>StepOutput`. The steps are in `steps.rs`.

use hf_driver::{step_read_input, step_read_output};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::info::{NodeInfo, WindowInfo};
use crate::target::Target;

/// Input of `window_info`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct WindowInfoStepInput {
    /// The window to describe.
    pub window: Target,
}

/// Output of `window_info`: the window.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct WindowInfoStepOutput {
    #[serde(flatten)]
    pub window: WindowInfo,
}

/// Input of `list_windows`: none.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ListWindowsStepInput {}

/// An application whose windows could not be listed, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UnavailableApp {
    pub app: String,
    pub reason: String,
}

/// Output of `list_windows`: every top-level window of every application that could be listed.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ListWindowsStepOutput {
    pub windows: Vec<WindowInfo>,
    /// Applications left out, with the reason: a browser that exposes no accessibility tree (a
    /// Chromium browser needs `--force-renderer-accessibility`, and a new window of a browser that
    /// is already running joins it and ignores the flag: start it with its own `--user-data-dir`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable: Vec<UnavailableApp>,
}

/// Input of `eval`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct EvalStepInput {
    /// The expression to evaluate: `{"scheme": "cel", "kind": "json", "body": "steps['1'].total == 0 ? 1 : 2"}`.
    /// In a plan it reads the results of the steps done so far as `steps['<step id>']`.
    pub predicate: hf_core::Expr,
}

/// Output of `eval`: the value of the expression. As the result of a step with branches it picks
/// the branch, so it must be a whole number from 1: the branch number (`cond ? 1 : 2`). A bool is an error.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct EvalStepOutput {
    pub value: serde_json::Value,
}

/// Input of `search`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SearchStepInput {
    /// An xa11y selector, such as `link` or `link[name*="Spain"]` or
    /// `window[name*="Chrome"] heading`. Unlike a target it may match any number of elements.
    /// Roles are snake_case names such as `window`, `toolbar`, `button`, `link`, `heading`,
    /// `text_field` (an edit box: Chrome's address bar is `text_field[name="Address and search bar"]`),
    /// `group`, `web_area`; a role that does not exist matches nothing, without an error.
    pub selector: String,
    /// The most nodes to give back (default 20, at most 200).
    pub limit: Option<usize>,
}

/// Output of `search`: the nodes the selector matches, with no children.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SearchStepOutput {
    /// How many elements match.
    pub total: usize,
    /// The first `limit` of them, in document order.
    pub nodes: Vec<NodeInfo>,
    /// Applications that could not be searched (a browser without an accessibility tree), with why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable: Vec<UnavailableApp>,
    /// Said when nothing matched and the selector names a role that does not exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

/// Input of `node_info`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct NodeInfoStepInput {
    /// The node to describe.
    pub node: Target,
}

/// Output of `node_info`: the node.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct NodeInfoStepOutput {
    #[serde(flatten)]
    pub node: NodeInfo,
}

/// Input of `tree`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TreeStepInput {
    /// A window or a node.
    pub root: Target,
    /// How deep to go.
    pub depth: Option<usize>,
    /// How many nodes at most.
    pub nodes: Option<usize>,
}

/// Output of `tree`: the root node with its descendants; empty if the capture had no root.
#[step_read_output]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct TreeStepOutput {
    #[serde(flatten)]
    pub tree: Option<NodeInfo>,
}

/// Input of `call_llm`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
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
