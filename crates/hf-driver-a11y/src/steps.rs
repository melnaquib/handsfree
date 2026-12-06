//! The steps of [`A11yDriver`], in the one `impl` block pmcp's `#[mcp_server]` allows per type.
//! Their input and output structs are in `steps_read.rs` and `steps_act.rs`.

use std::process::{Command, Stdio};
use std::time::Duration;

use hf_driver::{driver, human, Driver, StepError};
use pmcp::RequestHandlerExtra;
use xa11y::capture::CaptureOptions;
use xa11y::Role;

use crate::driver::A11yDriver;
use crate::info::{NodeInfo, WindowInfo};
use crate::steps_act::*;
use crate::steps_read::*;

/// The title of a box when the step gives none.
const DIALOG_TITLE: &str = "handsfree";

/// Tree limits when the caller gives none.
const DEFAULT_DEPTH: usize = 8;
const DEFAULT_NODES: usize = 500;

/// Accessibility actions tried, in order, when a click is requested.
const CLICK_ACTIONS: [&str; 4] = ["press", "click", "toggle", "activate"];

#[driver(prefix = "a11y")]
impl A11yDriver {
    /// Asks the configured `llm` endpoint (see the `llm` settings).
    #[step_read]
    pub fn call_llm(
        &self,
        input: CallLlmStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<CallLlmStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("call_llm"))
    }

    /// Asks the configured `jev` endpoint (see the `jev` settings).
    #[step_read]
    pub fn call_jev(
        &self,
        input: CallJevStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<CallJevStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("call_jev"))
    }

    /// Info about a window.
    #[step_read]
    pub fn window_info(
        &self,
        input: WindowInfoStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<WindowInfoStepOutput, StepError> {
        let el = input.window.resolve(&self.provider()?)?;
        Ok(WindowInfoStepOutput {
            window: WindowInfo::of(el.data(), el.pid()),
        })
    }

    /// Info about a node.
    #[step_read]
    pub fn node_info(
        &self,
        input: NodeInfoStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<NodeInfoStepOutput, StepError> {
        Ok(NodeInfoStepOutput {
            node: NodeInfo::of(input.node.resolve(&self.provider()?)?.data()),
        })
    }

    /// The tree of a window or node.
    #[step_read]
    pub fn tree(
        &self,
        input: TreeStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<TreeStepOutput, StepError> {
        let options = CaptureOptions::new()
            .max_depth(input.depth.unwrap_or(DEFAULT_DEPTH))
            .max_nodes(input.nodes.unwrap_or(DEFAULT_NODES));
        let capture = input
            .root
            .resolve(&self.provider()?)?
            .capture(&options)
            .map_err(StepError::failed)?;
        Ok(TreeStepOutput {
            tree: NodeInfo::from_capture(&capture, 0),
        })
    }

    /// Asks the human a Yes/No question and waits. Only a press of Yes is `confirmed`; No, a closed
    /// box, a timeout and no dialog available are all `false`.
    #[step_act(plan(human_ix = "wait"))]
    pub fn user_confirm(
        &self,
        input: UserConfirmStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<UserConfirmStepOutput, StepError> {
        Ok(UserConfirmStepOutput {
            confirmed: human::confirm(
                input.title.as_deref().unwrap_or(DIALOG_TITLE),
                &input.message,
                input.timeout_ms.map(Duration::from_millis),
            ),
        })
    }

    /// Tells the human something and waits for OK. `acknowledged` is `false` after a timeout or
    /// when no dialog is available.
    #[step_act(plan(human_ix = "notify"))]
    pub fn user_notify(
        &self,
        input: UserNotifyStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<UserNotifyStepOutput, StepError> {
        Ok(UserNotifyStepOutput {
            acknowledged: human::notify(
                input.title.as_deref().unwrap_or(DIALOG_TITLE),
                &input.message,
                input.timeout_ms.map(Duration::from_millis),
            ),
        })
    }

    /// Ends the run this call belongs to: the plan goes no further. `success` says whether the run
    /// reached its goal. Needs `run_cxt`.
    #[step_act(
        safety(destructive = false, idempotent = true),
        plan(changes_ui = false)
    )]
    pub fn run_end(
        &self,
        input: RunEndStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<RunEndStepOutput, StepError> {
        let ended = Driver::end_run(self, input.run_cxt, input.success)?;
        Ok(RunEndStepOutput { ended })
    }

    /// Brings a window to the front, or focuses a node.
    #[step_act]
    pub fn focus(
        &self,
        input: FocusStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<FocusStepOutput, StepError> {
        let el = input.target.resolve(&self.provider()?)?;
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
        _extra: RequestHandlerExtra,
    ) -> Result<CloseWindowStepOutput, StepError> {
        input
            .window
            .resolve(&self.provider()?)?
            .close()
            .map_err(StepError::failed)?;
        Ok(CloseWindowStepOutput { dispatched: true })
    }

    /// Performs an accessibility action on a node.
    #[step_act]
    pub fn invoke(
        &self,
        input: InvokeStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<InvokeStepOutput, StepError> {
        input
            .node
            .resolve(&self.provider()?)?
            .perform_action(&input.name)
            .map_err(StepError::failed)?;
        Ok(InvokeStepOutput { dispatched: true })
    }

    /// Tries the accessibility actions that mean "click".
    #[step_act]
    pub fn click(
        &self,
        input: ClickStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClickStepOutput, StepError> {
        let el = input.node.resolve(&self.provider()?)?;
        let name = CLICK_ACTIONS
            .iter()
            .find(|a| el.data().actions.iter().any(|x| x == *a))
            .ok_or_else(|| StepError::BadArgs("the node has no action to click".into()))?;
        el.perform_action(name).map_err(StepError::failed)?;
        Ok(ClickStepOutput { dispatched: true })
    }

    /// Sets the value of a node.
    #[step_act]
    pub fn set_value(
        &self,
        input: SetValueStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<SetValueStepOutput, StepError> {
        input
            .node
            .resolve(&self.provider()?)?
            .set_value(&input.value)
            .map_err(StepError::failed)?;
        Ok(SetValueStepOutput { dispatched: true })
    }

    /// Types text into a node.
    #[step_act]
    pub fn type_text(
        &self,
        input: TypeTextStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<TypeTextStepOutput, StepError> {
        input
            .node
            .resolve(&self.provider()?)?
            .type_text(&input.text)
            .map_err(StepError::failed)?;
        Ok(TypeTextStepOutput { dispatched: true })
    }

    /// Starts a program directly, with no shell.
    #[step_act]
    pub fn launch_program(
        &self,
        input: LaunchProgramStepInput,
        _extra: RequestHandlerExtra,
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
        _extra: RequestHandlerExtra,
    ) -> Result<OpenTargetStepOutput, StepError> {
        opener::open(&input.target).map_err(StepError::failed)?;
        Ok(OpenTargetStepOutput { dispatched: true })
    }

    /// Puts text on the clipboard. The text is kept until something else is copied.
    #[step_act(
        safety(idempotent = true),
        plan(changes_ui = false, uses_input = false, needs_focus = false)
    )]
    pub fn clipboard_copy(
        &self,
        input: ClipboardCopyStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClipboardCopyStepOutput, StepError> {
        self.clipboard().copy(&input.text)?;
        Ok(ClipboardCopyStepOutput { dispatched: true })
    }

    /// Puts text on the clipboard, sends the paste chord to the focused element, and puts the
    /// previous clipboard text back. Only text is restored. Fails when the session has no usable
    /// clipboard (GNOME on Wayland has no data-control protocol).
    #[step_act]
    pub fn clipboard_paste(
        &self,
        input: ClipboardPasteStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClipboardPasteStepOutput, StepError> {
        let out = self
            .clipboard()
            .paste(&input.text, input.chord.as_deref())?;
        Ok(ClipboardPasteStepOutput {
            dispatched: out.dispatched,
            restored: out.restored,
        })
    }
}
