//! The act steps: associated functions of [`A11yDriver`] that change something.

use std::process::{Command, Stdio};

use hf_driver::{driver, step_act, StepError, StepResult};
use serde_json::json;
use xa11y::Role;

use crate::driver::A11yDriver;
use crate::target::Target;

/// Accessibility actions tried, in order, when a click is requested.
const CLICK_ACTIONS: [&str; 4] = ["press", "click", "toggle", "activate"];

fn done() -> StepResult {
    Ok(json!({ "dispatched": true }))
}

#[driver]
impl A11yDriver {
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
}
