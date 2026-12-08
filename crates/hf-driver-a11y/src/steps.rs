//! The steps of [`A11yDriver`], in the one `impl` block pmcp's `#[mcp_server]` allows per type.
//! Their input and output structs are in `steps_read.rs` and `steps_act.rs`.
//!
//! Every step is an `async fn`. A step that calls xa11y, starts a process or touches the clipboard
//! does it inside `blocking`, so a slow desktop call never holds a runtime worker; a step that
//! asks the human awaits the dialog, so only that step waits. The futures must be `Send` (the
//! tool handler pmcp generates is `#[async_trait]`): no xa11y element is held across an `.await`.

use std::process::{Command, Stdio};
use std::time::Duration;

use hf_driver::{driver, human, Driver, StepError};
use pmcp::RequestHandlerExtra;
use xa11y::capture::CaptureOptions;
use xa11y::Role;

use crate::driver::{blocking, A11yDriver};
use crate::info::{NodeInfo, WindowInfo};
use crate::keys::parse_key;
use crate::steps_act::*;
use crate::steps_read::*;
use crate::target::find_all;
use crate::windows::{do_window_op, WindowOp};

/// The title of a box when the step gives none.
const DIALOG_TITLE: &str = "handsfree";

/// Tree limits when the caller gives none.
const DEFAULT_DEPTH: usize = 8;
const DEFAULT_NODES: usize = 500;

/// Nodes `search` gives back when the caller gives no limit, and the most it ever gives.
const DEFAULT_SEARCH: usize = 20;
const MAX_SEARCH: usize = 200;

/// Accessibility actions tried, in order, when a click is requested.
const CLICK_ACTIONS: [&str; 4] = ["press", "click", "toggle", "activate"];

#[driver(prefix = "a11y")]
impl A11yDriver {
    /// Asks the configured `llm` endpoint (see the `llm` settings).
    #[step_read]
    pub async fn call_llm(
        &self,
        input: CallLlmStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<CallLlmStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("call_llm"))
    }

    /// Asks the configured `jev` endpoint (see the `jev` settings).
    #[step_read]
    pub async fn call_jev(
        &self,
        input: CallJevStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<CallJevStepOutput, StepError> {
        let _ = input;
        Err(StepError::Unsupported("call_jev"))
    }

    /// Info about a window.
    #[step_read]
    pub async fn window_info(
        &self,
        input: WindowInfoStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<WindowInfoStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let el = input.window.resolve(&d.provider()?)?;
            Ok(WindowInfoStepOutput {
                window: WindowInfo::of(el.data(), el.pid()),
            })
        })
        .await
    }

    /// Evaluates an expression (CEL) and gives its value. In a plan it reads the results of the
    /// earlier steps (`steps['1']`); put branches under this step, or any step, and its value picks
    /// the branch: `true` is branch 1, `false` is branch 2, a whole number is the branch itself.
    #[step_read]
    pub async fn eval(
        &self,
        input: EvalStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<EvalStepOutput, StepError> {
        let engine = input
            .run_cxt
            .as_ref()
            .and_then(|c| self.engine(&c.run_id))
            .unwrap_or_default();
        let value = engine.eval(&input.predicate)?;
        Ok(EvalStepOutput { value })
    }

    /// Lists the top-level windows of every application: title, process, bounds, focus and state.
    /// An application that cannot be read (a browser without an accessibility tree) is named in
    /// `unavailable` with the reason; it does not make the call fail.
    #[step_read]
    pub async fn list_windows(
        &self,
        input: ListWindowsStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ListWindowsStepOutput, StepError> {
        let _ = input;
        let d = self.clone();
        blocking(move || {
            let provider = d.provider()?;
            let apps = provider.get_children(None).map_err(StepError::failed)?;
            let mut windows = Vec::new();
            let mut unavailable = Vec::new();
            for app in &apps {
                // One application that cannot be read must not hide the others.
                match provider.app_windows(app) {
                    Ok(found) => windows.extend(
                        found
                            .iter()
                            .filter(|w| w.role == Role::Window)
                            .map(|w| WindowInfo::of(w, w.pid.or(app.pid))),
                    ),
                    Err(e) => unavailable.push(UnavailableApp {
                        app: app.name.clone().unwrap_or_default(),
                        reason: e.to_string(),
                    }),
                }
            }
            Ok(ListWindowsStepOutput {
                windows,
                unavailable,
            })
        })
        .await
    }

    /// Finds the nodes an xa11y selector matches, anywhere on the desktop, and describes each
    /// without its children. Use it to find a node, then aim a step at a selector that matches
    /// only that node.
    #[step_read]
    pub async fn search(
        &self,
        input: SearchStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<SearchStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let (found, skipped) = find_all(&d.provider()?, &input.selector)?;
            let limit = input.limit.unwrap_or(DEFAULT_SEARCH).min(MAX_SEARCH);
            let hint = if found.is_empty() {
                crate::target::unknown_roles_hint(&input.selector)
            } else {
                None
            };
            Ok(SearchStepOutput {
                hint,
                total: found.len(),
                nodes: found
                    .iter()
                    .take(limit)
                    .map(|el| NodeInfo::of(el.data()))
                    .collect(),
                unavailable: skipped
                    .into_iter()
                    .map(|(app, reason)| UnavailableApp { app, reason })
                    .collect(),
            })
        })
        .await
    }

    /// Info about a node.
    #[step_read]
    pub async fn node_info(
        &self,
        input: NodeInfoStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<NodeInfoStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            Ok(NodeInfoStepOutput {
                node: NodeInfo::of(input.node.resolve(&d.provider()?)?.data()),
            })
        })
        .await
    }

    /// The tree of a window or node.
    #[step_read]
    pub async fn tree(
        &self,
        input: TreeStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<TreeStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let options = CaptureOptions::new()
                .max_depth(input.depth.unwrap_or(DEFAULT_DEPTH))
                .max_nodes(input.nodes.unwrap_or(DEFAULT_NODES));
            let capture = input
                .root
                .resolve(&d.provider()?)?
                .capture(&options)
                .map_err(StepError::failed)?;
            Ok(TreeStepOutput {
                tree: NodeInfo::from_capture(&capture, 0),
            })
        })
        .await
    }

    /// Asks the human a Yes/No question and waits. Only a press of Yes is `confirmed`; No, a closed
    /// box, a timeout and no dialog available are all `false`.
    #[step_act(plan(human_ix = "wait"))]
    pub async fn user_confirm(
        &self,
        input: UserConfirmStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<UserConfirmStepOutput, StepError> {
        Ok(UserConfirmStepOutput {
            confirmed: human::confirm(
                input.title.as_deref().unwrap_or(DIALOG_TITLE),
                &input.message,
                input.timeout_ms.map(Duration::from_millis),
            )
            .await,
        })
    }

    /// Tells the human something and waits for OK. `acknowledged` is `false` after a timeout or
    /// when no dialog is available.
    #[step_act(plan(human_ix = "notify"))]
    pub async fn user_notify(
        &self,
        input: UserNotifyStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<UserNotifyStepOutput, StepError> {
        Ok(UserNotifyStepOutput {
            acknowledged: human::notify(
                input.title.as_deref().unwrap_or(DIALOG_TITLE),
                &input.message,
                input.timeout_ms.map(Duration::from_millis),
            )
            .await,
        })
    }

    /// Ends the run this call belongs to: the plan goes no further. `success` says whether the run
    /// reached its goal. Needs `run_cxt`.
    #[step_act(
        safety(destructive = false, idempotent = true),
        plan(changes_ui = false)
    )]
    pub async fn run_end(
        &self,
        input: RunEndStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<RunEndStepOutput, StepError> {
        let ended = Driver::end_run(self, input.run_cxt, input.success)?;
        Ok(RunEndStepOutput { ended })
    }

    /// Brings a window to the front, or focuses a node.
    #[step_act]
    pub async fn focus(
        &self,
        input: FocusStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<FocusStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let el = input.target.resolve(&d.provider()?)?;
            if el.data().role == Role::Window {
                // The window manager first: where accessibility cannot move the focus (GNOME
                // Wayland) only the Shell can. A failure there is not an error: try accessibility.
                if let Some(wm) = d.window_manager() {
                    let title = el.data().name.clone().unwrap_or_default();
                    if do_window_op(wm.as_ref(), WindowOp::Activate, el.pid(), &title).is_ok() {
                        return Ok(FocusStepOutput {
                            dispatched: true,
                            via: "window_manager".into(),
                        });
                    }
                }
                el.activate()
            } else {
                el.focus()
            }
            .map_err(StepError::failed)?;
            Ok(FocusStepOutput {
                dispatched: true,
                via: "accessibility".into(),
            })
        })
        .await
    }

    /// Closes a window. The app may ask to save, so the result never says the window is gone.
    #[step_act]
    pub async fn close_window(
        &self,
        input: CloseWindowStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<CloseWindowStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let el = input.window.resolve(&d.provider()?)?;
            if let Some(wm) = d.window_manager() {
                let title = el.data().name.clone().unwrap_or_default();
                if do_window_op(wm.as_ref(), WindowOp::Close, el.pid(), &title).is_ok() {
                    return Ok(CloseWindowStepOutput {
                        dispatched: true,
                        via: "window_manager".into(),
                    });
                }
            }
            el.close().map_err(StepError::failed)?;
            Ok(CloseWindowStepOutput {
                dispatched: true,
                via: "accessibility".into(),
            })
        })
        .await
    }

    /// Performs an accessibility action on a node.
    #[step_act]
    pub async fn invoke(
        &self,
        input: InvokeStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<InvokeStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            input
                .node
                .resolve(&d.provider()?)?
                .perform_action(&input.name)
                .map_err(StepError::failed)?;
            Ok(InvokeStepOutput { dispatched: true })
        })
        .await
    }

    /// Tries the accessibility actions that mean "click".
    #[step_act]
    pub async fn click(
        &self,
        input: ClickStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClickStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let el = input.node.resolve(&d.provider()?)?;
            let name = CLICK_ACTIONS
                .iter()
                .find(|a| el.data().actions.iter().any(|x| x == *a))
                .ok_or_else(|| StepError::BadArgs("the node has no action to click".into()))?;
            el.perform_action(name).map_err(StepError::failed)?;
            Ok(ClickStepOutput { dispatched: true })
        })
        .await
    }

    /// Sets the value of a node.
    #[step_act]
    pub async fn set_value(
        &self,
        input: SetValueStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<SetValueStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            input
                .node
                .resolve(&d.provider()?)?
                .set_value(&input.value)
                .map_err(StepError::failed)?;
            Ok(SetValueStepOutput { dispatched: true })
        })
        .await
    }

    /// Types text into a node.
    #[step_act]
    pub async fn type_text(
        &self,
        input: TypeTextStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<TypeTextStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            input
                .node
                .resolve(&d.provider()?)?
                .type_text(&input.text)
                .map_err(StepError::failed)?;
            Ok(TypeTextStepOutput { dispatched: true })
        })
        .await
    }

    /// Taps a key, or a key with modifiers (`ctrl+l`, `shift+tab`), on the focused element: for
    /// Enter, Escape, Tab, shortcuts. It types no text: use `type_text` for that.
    #[step_act]
    pub async fn press_key(
        &self,
        input: PressKeyStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<PressKeyStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let (key, held) = parse_key(&input.key)?;
            d.input()?
                .keyboard()
                .chord(key, &held)
                .map_err(StepError::failed)?;
            Ok(PressKeyStepOutput { dispatched: true })
        })
        .await
    }

    /// Types text with the keyboard into whatever has the focus, one key press per character, as
    /// the user would. Use it where a node takes no text through accessibility (`set_value` and
    /// `type_text` fail on Chrome's address bar): press `ctrl+l` with `press_key`, then type, then
    /// press `enter`. The keys go to the window that has the keyboard focus, which may not be the
    /// one you mean on a desktop that refuses to move the focus (Wayland): check the focus first.
    #[step_act]
    pub async fn type_keys(
        &self,
        input: TypeKeysStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<TypeKeysStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            d.input()?
                .keyboard()
                .type_text(&input.text)
                .map_err(StepError::failed)?;
            Ok(TypeKeysStepOutput { dispatched: true })
        })
        .await
    }

    /// Starts a program directly, with no shell.
    #[step_act]
    pub async fn launch_program(
        &self,
        input: LaunchProgramStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<LaunchProgramStepOutput, StepError> {
        blocking(move || {
            let mut child = Command::new(input.program)
                .args(input.args.unwrap_or_default())
                .envs(input.env.unwrap_or_default())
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
        })
        .await
    }

    /// Opens a file or URL with the default handler.
    #[step_act]
    pub async fn open_target(
        &self,
        input: OpenTargetStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<OpenTargetStepOutput, StepError> {
        blocking(move || {
            opener::open(&input.target).map_err(StepError::failed)?;
            Ok(OpenTargetStepOutput { dispatched: true })
        })
        .await
    }

    /// Puts text on the clipboard. The text is kept until something else is copied.
    #[step_act(
        safety(idempotent = true),
        plan(changes_ui = false, uses_input = false, needs_focus = false)
    )]
    pub async fn clipboard_copy(
        &self,
        input: ClipboardCopyStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClipboardCopyStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            d.clipboard().copy(&input.text)?;
            Ok(ClipboardCopyStepOutput { dispatched: true })
        })
        .await
    }

    /// Puts text on the clipboard, sends the paste chord to the focused element, and puts the
    /// previous clipboard text back. Only text is restored. Fails when the session has no usable
    /// clipboard (GNOME on Wayland has no data-control protocol).
    #[step_act]
    pub async fn clipboard_paste(
        &self,
        input: ClipboardPasteStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClipboardPasteStepOutput, StepError> {
        let d = self.clone();
        blocking(move || {
            let out = d.clipboard().paste(&input.text, input.chord.as_deref())?;
            Ok(ClipboardPasteStepOutput {
                dispatched: out.dispatched,
                restored: out.restored,
            })
        })
        .await
    }
}
