//! The read steps: associated functions of [`A11yDriver`] that look and change nothing. Each takes
//! one `<Step>StepInput` and returns a `<Step>StepOutput`.

use hf_driver::{driver, step_read, step_read_input, step_read_output, StepError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use xa11y::capture::CaptureOptions;

use crate::driver::A11yDriver;
use crate::info::{NodeInfo, WindowInfo};
use crate::target::Target;

/// Tree limits when the caller gives none.
const DEFAULT_DEPTH: usize = 8;
const DEFAULT_NODES: usize = 500;

/// Input of `window_info`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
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

/// Input of `node_info`.
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(transform = ::hf_core::add_run_cxt)]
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
#[schemars(transform = ::hf_core::add_run_cxt)]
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

#[driver]
impl A11yDriver {
    /// Asks the configured `llm` endpoint (see the `llm` settings).
    #[step_read]
    pub fn call_llm(&self, input: CallLlmStepInput) -> Result<CallLlmStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("call_llm"))
    }

    /// Asks the configured `jev` endpoint (see the `jev` settings).
    #[step_read]
    pub fn call_jev(&self, input: CallJevStepInput) -> Result<CallJevStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("call_jev"))
    }

    /// Info about a window.
    #[step_read]
    pub fn window_info(
        &self,
        input: WindowInfoStepInput,
    ) -> Result<WindowInfoStepOutput, StepError> {
        let el = input.window.element()?;
        Ok(WindowInfoStepOutput {
            window: WindowInfo::of(el.data(), el.pid()),
        })
    }

    /// Info about a node.
    #[step_read]
    pub fn node_info(&self, input: NodeInfoStepInput) -> Result<NodeInfoStepOutput, StepError> {
        Ok(NodeInfoStepOutput {
            node: NodeInfo::of(input.node.element()?.data()),
        })
    }

    /// The tree of a window or node.
    #[step_read]
    pub fn tree(&self, input: TreeStepInput) -> Result<TreeStepOutput, StepError> {
        let options = CaptureOptions::new()
            .max_depth(input.depth.unwrap_or(DEFAULT_DEPTH))
            .max_nodes(input.nodes.unwrap_or(DEFAULT_NODES));
        let capture = input
            .root
            .element()?
            .capture(&options)
            .map_err(StepError::failed)?;
        Ok(TreeStepOutput {
            tree: NodeInfo::from_capture(&capture, 0),
        })
    }
}
