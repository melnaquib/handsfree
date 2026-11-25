//! The human side of an approval. Only an [`Approver`]'s answer can grant: no field of an action,
//! no message text and no model-supplied value is ever read as a grant.

use std::sync::Mutex;
use std::time::Duration;

use crate::action::ActionKind;

/// How long to wait for the human before the request counts as denied.
pub const APPROVAL_TIMEOUT: Duration = Duration::from_secs(120);

/// What is asked of the human.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub kind: ActionKind,
    pub message: String,
}

/// The human's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Grant,
    Deny,
    TimedOut,
}

/// Asks the human. Implemented by the GUI in the `handsfree` crate.
pub trait Approver: Send + Sync {
    fn ask(&self, request: &Request, timeout: Duration) -> Answer;
}

/// For runs with nobody to ask (headless): always denies.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoApprover;

impl Approver for NoApprover {
    fn ask(&self, _request: &Request, _timeout: Duration) -> Answer {
        Answer::Deny
    }
}

/// For tests: answers from a queue (`Deny` when empty) and records what it was asked.
#[derive(Debug, Default)]
pub struct ScriptedApprover {
    answers: Mutex<Vec<Answer>>,
    asked: Mutex<Vec<Request>>,
}

impl ScriptedApprover {
    /// Answers are given in the order listed.
    pub fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
        let mut v: Vec<Answer> = answers.into_iter().collect();
        v.reverse();
        Self {
            answers: Mutex::new(v),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// Requests seen so far.
    pub fn asked(&self) -> Vec<Request> {
        self.asked.lock().map(|a| a.clone()).unwrap_or_default()
    }
}

impl Approver for ScriptedApprover {
    fn ask(&self, request: &Request, _timeout: Duration) -> Answer {
        if let Ok(mut a) = self.asked.lock() {
            a.push(request.clone());
        }
        self.answers
            .lock()
            .ok()
            .and_then(|mut q| q.pop())
            .unwrap_or(Answer::Deny)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> Request {
        Request {
            kind: ActionKind::Approve,
            message: "ok?".into(),
        }
    }

    #[test]
    fn scripted_answers_in_order_then_deny() {
        let a = ScriptedApprover::new([Answer::Grant, Answer::TimedOut]);
        assert_eq!(a.ask(&req(), APPROVAL_TIMEOUT), Answer::Grant);
        assert_eq!(a.ask(&req(), APPROVAL_TIMEOUT), Answer::TimedOut);
        assert_eq!(a.ask(&req(), APPROVAL_TIMEOUT), Answer::Deny);
        assert_eq!(a.asked().len(), 3);
    }

    #[test]
    fn no_approver_denies() {
        assert_eq!(NoApprover.ask(&req(), APPROVAL_TIMEOUT), Answer::Deny);
    }

    #[test]
    fn timeout_is_two_minutes() {
        assert_eq!(APPROVAL_TIMEOUT, Duration::from_secs(120));
    }
}
