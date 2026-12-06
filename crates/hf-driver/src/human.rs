//! Asking the human, without knowing how. The host installs two plain functions once ([`install`]);
//! a driver then awaits [`confirm`], [`notify`] and [`approve_plan`]. This crate never depends on a
//! GUI library, so a driver can be built and tested without one.
//!
//! The functions are async: only the step that asks waits, the runtime goes on with other work.
//! Anything that is not an explicit Yes is a No: with nothing installed, [`confirm`] and [`notify`]
//! answer `false` and [`approve_plan`] denies. A box that nobody answers within its timeout
//! stays on screen (a native box cannot be closed from outside), but the waiting stops and the
//! answer is No.

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::Duration;

use crate::{ApprovalMode, Call, StepError, StepKind, StepSet};

/// The answer a [`DialogFn`] gives, later: `true` means the human pressed Yes (or OK); No, a closed
/// box and a timeout are `false`.
pub type DialogFuture = Pin<Box<dyn Future<Output = bool> + Send>>;

/// A function that shows a box and returns what will answer: `(title, message, timeout)`. The
/// strings are owned so the future does not borrow from the caller.
pub type DialogFn = fn(String, String, Option<Duration>) -> DialogFuture;

/// The installed functions: confirm, then notify.
static HOOK: OnceLock<(DialogFn, DialogFn)> = OnceLock::new();

/// Installs the dialogs the host provides: `confirm` for a Yes/No question, `notify` for a message
/// with OK. Done once, by the host, before any plan runs.
///
/// Returns `false`, and keeps what was installed before, when called a second time.
pub fn install(confirm: DialogFn, notify: DialogFn) -> bool {
    HOOK.set((confirm, notify)).is_ok()
}

/// Asks a Yes/No question and waits for the answer without holding the thread. `false` unless the
/// human pressed Yes; also `false` when nothing is installed.
pub async fn confirm(title: &str, message: &str, timeout: Option<Duration>) -> bool {
    match HOOK.get() {
        Some((f, _)) => f(title.to_owned(), message.to_owned(), timeout).await,
        None => false,
    }
}

/// Tells the human something and waits for OK without holding the thread. `false` unless OK was
/// pressed; also `false` when nothing is installed.
pub async fn notify(title: &str, message: &str, timeout: Option<Duration>) -> bool {
    match HOOK.get() {
        Some((_, f)) => f(title.to_owned(), message.to_owned(), timeout).await,
        None => false,
    }
}

/// The one question a plan that acts is asked before it starts. Nothing is asked for
/// [`ApprovalMode::None`] or when no call is an act step in `steps`. The question lists the step
/// names only, never targets or arguments (they can hold typed text or a password).
///
/// The human has `timeout` to answer: it is given to the dialog and also bounds the wait here, so
/// a dialog that ignores it cannot hang the plan. No answer in time counts as No.
///
/// `per_step_act` and `per_step` ask the same question: asking before each step needs the step
/// policy, which does not exist yet.
///
/// # Errors
/// [`StepError::Denied`]: the human said No, nobody answered within `timeout`, or nothing is
/// installed.
pub async fn approve_plan<R>(
    steps: &StepSet<R>,
    calls: &[Call],
    mode: ApprovalMode,
    timeout: Duration,
) -> Result<(), StepError> {
    let acts = calls
        .iter()
        .any(|c| matches!(steps.find(&c.step), Some((StepKind::Act, _))));
    if mode == ApprovalMode::None || !acts {
        return Ok(());
    }
    let text = plan_text(calls);
    let asked = confirm("handsfree: approve plan", &text, Some(timeout));
    match tokio::time::timeout(timeout, asked).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(StepError::Denied("the plan was not approved".into())),
        Err(_) => Err(StepError::Denied(
            "the plan question was not answered in time, which counts as No".into(),
        )),
    }
}

/// The question: how many steps, then their names in order.
fn plan_text(calls: &[Call]) -> String {
    let mut text = match calls.len() {
        1 => "Run this step?".to_string(),
        n => format!("Run these {n} steps in order?"),
    };
    for (i, call) in calls.iter().enumerate() {
        text.push_str(&format!("\n{}. {}", i + 1, call.step));
    }
    text
}

#[cfg(test)]
#[path = "human_tests.rs"]
mod tests;
