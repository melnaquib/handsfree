//! Connects the driver's [`Approver`] to the approval dialog: a request raised by the driver
//! becomes an [`ApprovalRequest`](crate::approval::ApprovalRequest) in the GUI, and only the
//! human's decision comes back. The driver can never answer for the human.

use std::time::Duration;

use hf_driver_a11y::{ActionKind, Answer, Approver, Request};

use crate::approval::{ApprovalKind, ApprovalRequester, Decision};

/// An [`Approver`] backed by the GUI's [`ApprovalRequester`].
#[derive(Debug, Clone)]
pub struct RequesterApprover(ApprovalRequester);

impl RequesterApprover {
    #[must_use]
    pub fn new(requester: ApprovalRequester) -> Self {
        Self(requester)
    }
}

/// Handoff and checkpoint keep their own kind in the dialog; everything else, including
/// policy-driven requests (password typing, launch, open), is shown as an approval.
fn dialog_kind(kind: ActionKind) -> ApprovalKind {
    match kind {
        ActionKind::Handoff => ApprovalKind::Handoff,
        ActionKind::Checkpoint => ApprovalKind::Checkpoint,
        _ => ApprovalKind::Approve,
    }
}

impl Approver for RequesterApprover {
    /// The dialog's `Decision` has no separate timed-out value: a timeout (or a closed GUI)
    /// is already a denial, so this never returns `Answer::TimedOut`.
    fn ask(&self, request: &Request, timeout: Duration) -> Answer {
        let ticket = self
            .0
            .request(dialog_kind(request.kind), request.message.clone());
        match ticket.wait_timeout(timeout) {
            Decision::Approved => Answer::Grant,
            Decision::Denied => Answer::Deny,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use std::thread;

    use super::*;
    use crate::approval::channel;

    fn request(kind: ActionKind) -> Request {
        Request {
            kind,
            message: "go?".into(),
        }
    }

    /// Ask on a thread, answer from the "GUI" side with `decision` (or not at all).
    fn run(
        kind: ActionKind,
        decision: Option<Decision>,
        timeout: Duration,
    ) -> (Answer, ApprovalKind) {
        let (requester, mut inbox) = channel();
        let approver = RequesterApprover::new(requester);
        let handle = thread::spawn(move || approver.ask(&request(kind), timeout));
        let mut shown = ApprovalKind::Approve;
        if let Some(d) = decision {
            loop {
                inbox.poll();
                if let Some(r) = inbox.current() {
                    shown = r.kind;
                    assert_eq!(r.message, "go?");
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
            inbox.decide(d);
        }
        (handle.join().unwrap(), shown)
    }

    #[test]
    fn grant_comes_only_from_the_dialog() {
        let (a, k) = run(
            ActionKind::Handoff,
            Some(Decision::Approved),
            Duration::from_secs(5),
        );
        assert_eq!(a, Answer::Grant);
        assert_eq!(k, ApprovalKind::Handoff);
    }

    #[test]
    fn deny_and_kinds() {
        let (a, k) = run(
            ActionKind::Checkpoint,
            Some(Decision::Denied),
            Duration::from_secs(5),
        );
        assert_eq!(a, Answer::Deny);
        assert_eq!(k, ApprovalKind::Checkpoint);
        let (_, k) = run(
            ActionKind::Type,
            Some(Decision::Denied),
            Duration::from_secs(5),
        );
        assert_eq!(k, ApprovalKind::Approve);
    }

    #[test]
    fn nobody_answering_is_a_denial() {
        let (a, _) = run(ActionKind::Approve, None, Duration::from_millis(50));
        assert_eq!(a, Answer::Deny);
    }
}
