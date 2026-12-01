//! The read steps: associated functions of [`A11yDriver`] that look and change nothing.

use hf_driver::{driver, reply, step_read, StepError, StepResult};
use xa11y::capture::CaptureOptions;

use crate::driver::A11yDriver;
use crate::info::{NodeInfo, WindowInfo};
use crate::target::Target;

/// Tree limits when the caller gives none.
const DEFAULT_DEPTH: usize = 8;
const DEFAULT_NODES: usize = 500;

#[driver]
impl A11yDriver {
    /// Target: a window.
    #[step_read]
    pub fn window_info(window: Target) -> StepResult {
        let el = window.element()?;
        reply(&WindowInfo::of(el.data(), el.pid()))
    }

    /// Target: a node.
    #[step_read]
    pub fn node_info(node: Target) -> StepResult {
        reply(&NodeInfo::of(node.element()?.data()))
    }

    /// Target: a window or node. Args: `depth`, `nodes`. Its tree.
    #[step_read]
    pub fn tree(root: Target, depth: Option<usize>, nodes: Option<usize>) -> StepResult {
        let options = CaptureOptions::new()
            .max_depth(depth.unwrap_or(DEFAULT_DEPTH))
            .max_nodes(nodes.unwrap_or(DEFAULT_NODES));
        let capture = root
            .element()?
            .capture(&options)
            .map_err(StepError::failed)?;
        reply(&NodeInfo::from_capture(&capture, 0))
    }
}
