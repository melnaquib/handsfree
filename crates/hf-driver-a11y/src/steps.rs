//! The steps: plain functions. Each takes what it needs and calls xa11y.

use std::process::{Command, Stdio};

use hf_driver::{reply, step_act, step_read, StepError, StepResult};
use serde_json::json;
use xa11y::capture::CaptureOptions;
use xa11y::Role;

use crate::info::{NodeInfo, WindowInfo};
use crate::target::Target;

/// Accessibility actions tried, in order, when a click is requested.
const CLICK_ACTIONS: [&str; 4] = ["press", "click", "toggle", "activate"];

/// Tree limits when the caller gives none.
const DEFAULT_DEPTH: usize = 8;
const DEFAULT_NODES: usize = 500;

fn done() -> StepResult {
    Ok(json!({ "dispatched": true }))
}

// ---- read steps ------------------------------------------------------------------------------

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

// ---- act steps -------------------------------------------------------------------------------

/// Target: a window (brought to the front) or a node.
#[step_act]
pub fn focus(target: Target) -> StepResult {
    let el = target.element()?;
    if el.data().role == Role::Window {
        el.activate()
    } else {
        el.focus()
    }
    .map_err(StepError::failed)?;
    done()
}

/// Target: a window. The app may ask to save, so the result never says the window is gone.
#[step_act]
pub fn close_window(window: Target) -> StepResult {
    window.element()?.close().map_err(StepError::failed)?;
    done()
}

/// Target: a node. Args: `name`, the accessibility action.
#[step_act]
pub fn invoke(node: Target, name: String) -> StepResult {
    node.element()?
        .perform_action(&name)
        .map_err(StepError::failed)?;
    done()
}

/// Target: a node. Tries the accessibility actions that mean "click".
#[step_act]
pub fn click(node: Target) -> StepResult {
    let el = node.element()?;
    let name = CLICK_ACTIONS
        .iter()
        .find(|a| el.data().actions.iter().any(|x| x == *a))
        .ok_or_else(|| StepError::BadArgs("the node has no action to click".into()))?;
    el.perform_action(name).map_err(StepError::failed)?;
    done()
}

/// Target: a node. Args: `value`.
#[step_act]
pub fn set_value(node: Target, value: String) -> StepResult {
    node.element()?
        .set_value(&value)
        .map_err(StepError::failed)?;
    done()
}

/// Target: a node. Args: `text`.
#[step_act]
pub fn type_text(node: Target, text: String) -> StepResult {
    node.element()?
        .type_text(&text)
        .map_err(StepError::failed)?;
    done()
}

/// No target. Args: `program`, `args`. Starts the program directly, with no shell.
#[step_act]
pub fn launch_program(program: String, args: Option<Vec<String>>) -> StepResult {
    let mut child = Command::new(program)
        .args(args.unwrap_or_default())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(StepError::failed)?;
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(json!({ "dispatched": true, "pid": pid }))
}

/// No target. Args: `target`, a file or URL for the default handler.
#[step_act]
pub fn open_target(target: String) -> StepResult {
    opener::open(&target).map_err(StepError::failed)?;
    done()
}
