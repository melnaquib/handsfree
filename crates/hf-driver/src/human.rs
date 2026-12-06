//! Asking the human, without knowing how. The host installs two plain functions once ([`install`]);
//! a driver then calls [`confirm`], [`notify`] and [`approve_plan`]. This crate never depends on a
//! GUI library, so a driver can be built and tested without one.
//!
//! Anything that is not an explicit Yes is a No: with nothing installed, [`confirm`] and [`notify`]
//! answer `false` and [`approve_plan`] denies. The functions block the calling thread until the
//! human answers or the timeout passes.

use std::sync::OnceLock;
use std::time::Duration;

use crate::{ApprovalMode, Call, StepError, StepKind, StepSet};

/// A function that shows a box and waits: `(title, message, timeout)`. `true` means the human
/// pressed Yes (or OK); No, a closed box and a timeout are `false`.
pub type DialogFn = fn(&str, &str, Option<Duration>) -> bool;

/// The installed functions: confirm, then notify.
static HOOK: OnceLock<(DialogFn, DialogFn)> = OnceLock::new();

/// Installs the dialogs the host provides: `confirm` for a Yes/No question, `notify` for a message
/// with OK. Done once, by the host, before any plan runs.
///
/// Returns `false`, and keeps what was installed before, when called a second time.
pub fn install(confirm: DialogFn, notify: DialogFn) -> bool {
    HOOK.set((confirm, notify)).is_ok()
}

/// Asks a Yes/No question. `false` unless the human pressed Yes; also `false` when nothing is
/// installed.
#[must_use]
pub fn confirm(title: &str, message: &str, timeout: Option<Duration>) -> bool {
    HOOK.get().is_some_and(|(f, _)| f(title, message, timeout))
}

/// Tells the human something and waits for OK. `false` unless OK was pressed; also `false` when
/// nothing is installed.
#[must_use]
pub fn notify(title: &str, message: &str, timeout: Option<Duration>) -> bool {
    HOOK.get().is_some_and(|(_, f)| f(title, message, timeout))
}

/// The one question a plan that acts is asked before it starts. Nothing is asked for
/// [`ApprovalMode::None`] or when no call is an act step in `steps`. The question lists the step
/// names only, never targets or arguments (they can hold typed text or a password), and has no
/// timeout.
///
/// `per_step_act` and `per_step` ask the same question: asking before each step needs the step
/// policy, which does not exist yet.
///
/// # Errors
/// [`StepError::Denied`]: the human said No, or nothing is installed.
pub fn approve_plan<R>(
    steps: &StepSet<R>,
    calls: &[Call],
    mode: ApprovalMode,
) -> Result<(), StepError> {
    let acts = calls
        .iter()
        .any(|c| matches!(steps.find(&c.step), Some((StepKind::Act, _))));
    if mode == ApprovalMode::None || !acts {
        return Ok(());
    }
    if confirm("handsfree: approve plan", &plan_text(calls), None) {
        Ok(())
    } else {
        Err(StepError::Denied("the plan was not approved".into()))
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
