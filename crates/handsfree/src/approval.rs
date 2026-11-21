//! Approval requests: code that needs a human asks through an
//! [`ApprovalRequester`]; only the GUI's [`ApprovalInbox`] can answer.
//!
//! Only the human can grant. The requester side (held by the run engine, and
//! never by an MCP tool) can ask and wait, but has no way to produce a
//! decision. Anything that is not an explicit approval is a denial: a closed
//! GUI, a dropped request and a timeout all give [`Decision::Denied`].

use eframe::egui;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

/// What kind of human decision is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalKind {
    /// An approval op.
    Approve,
    /// Handing control to the human.
    Handoff,
    /// A checkpoint the human must confirm.
    Checkpoint,
}

impl ApprovalKind {
    fn label(self) -> &'static str {
        match self {
            Self::Approve => "Approve",
            Self::Handoff => "Handoff",
            Self::Checkpoint => "Checkpoint",
        }
    }
}

/// A request shown to the human.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    /// Unique per run.
    pub id: u64,
    /// Kind of decision.
    pub kind: ApprovalKind,
    /// What is being asked.
    pub message: String,
}

/// The human's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Explicitly approved by the human.
    Approved,
    /// Denied, or not answered.
    Denied,
}

#[derive(Debug)]
struct Pending {
    request: ApprovalRequest,
    reply: mpsc::Sender<Decision>,
}

/// Asks for approval. Cloneable and sendable; it cannot answer.
#[derive(Debug, Clone)]
pub struct ApprovalRequester {
    tx: mpsc::Sender<Pending>,
    next_id: Arc<AtomicU64>,
}

/// The answering side. Lives in the GUI; not `Clone`.
#[derive(Debug)]
pub struct ApprovalInbox {
    rx: mpsc::Receiver<Pending>,
    queue: VecDeque<Pending>,
}

/// Waits for the decision on one request.
#[derive(Debug)]
pub struct ApprovalTicket {
    id: u64,
    rx: mpsc::Receiver<Decision>,
}

/// A connected requester and inbox.
#[must_use]
pub fn channel() -> (ApprovalRequester, ApprovalInbox) {
    let (tx, rx) = mpsc::channel();
    (
        ApprovalRequester {
            tx,
            next_id: Arc::new(AtomicU64::new(1)),
        },
        ApprovalInbox {
            rx,
            queue: VecDeque::new(),
        },
    )
}

impl ApprovalRequester {
    /// Raise a request. If nobody can answer (the GUI is gone) the ticket is
    /// already denied.
    pub fn request(&self, kind: ApprovalKind, message: impl Into<String>) -> ApprovalTicket {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (reply, rx) = mpsc::channel();
        let pending = Pending {
            request: ApprovalRequest {
                id,
                kind,
                message: message.into(),
            },
            reply,
        };
        // On failure the pending value (and its reply sender) is dropped, so
        // the ticket reads as denied.
        let _ = self.tx.send(pending);
        ApprovalTicket { id, rx }
    }
}

impl ApprovalTicket {
    /// The request id.
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Block until the human answers; a closed GUI is a denial.
    #[must_use]
    pub fn wait(self) -> Decision {
        self.rx.recv().unwrap_or(Decision::Denied)
    }

    /// Like [`Self::wait`], but a timeout is a denial.
    #[must_use]
    pub fn wait_timeout(self, timeout: Duration) -> Decision {
        match self.rx.recv_timeout(timeout) {
            Ok(d) => d,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => Decision::Denied,
        }
    }

    /// The decision if there is one yet; `None` while still pending.
    #[must_use]
    pub fn try_decision(&self) -> Option<Decision> {
        match self.rx.try_recv() {
            Ok(d) => Some(d),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Decision::Denied),
        }
    }
}

impl ApprovalInbox {
    /// Move newly arrived requests into the queue.
    pub fn poll(&mut self) {
        while let Ok(p) = self.rx.try_recv() {
            self.queue.push_back(p);
        }
    }

    /// The request to show now (oldest first).
    #[must_use]
    pub fn current(&self) -> Option<&ApprovalRequest> {
        self.queue.front().map(|p| &p.request)
    }

    /// Answer the current request. Only the GUI holds an inbox, so only the
    /// human (through the dialog) can reach this.
    pub fn decide(&mut self, decision: Decision) {
        if let Some(p) = self.queue.pop_front() {
            let _ = p.reply.send(decision);
        }
    }
}

/// Draw the approval dialog content; returns the decision when a button is
/// pressed.
pub fn show(ui: &mut egui::Ui, request: &ApprovalRequest) -> Option<Decision> {
    ui.heading("Approval needed");
    ui.label(format!("Kind: {}", request.kind.label()));
    ui.label(&request.message);
    let mut decision = None;
    ui.horizontal(|ui| {
        if ui.button("Approve").clicked() {
            decision = Some(Decision::Approved);
        }
        if ui.button("Deny").clicked() {
            decision = Some(Decision::Denied);
        }
    });
    decision
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    #[test]
    fn approve_and_deny_reach_the_asker_in_order() {
        let (req, mut inbox) = channel();
        let t1 = req.request(ApprovalKind::Approve, "first");
        let t2 = req.request(ApprovalKind::Handoff, "second");
        assert_ne!(t1.id(), t2.id());
        inbox.poll();
        assert_eq!(inbox.current().map(|r| r.message.as_str()), Some("first"));
        inbox.decide(Decision::Approved);
        assert_eq!(inbox.current().map(|r| r.message.as_str()), Some("second"));
        inbox.decide(Decision::Denied);
        assert_eq!(t1.wait(), Decision::Approved);
        assert_eq!(t2.wait(), Decision::Denied);
    }

    #[test]
    fn pending_is_none_until_answered() {
        let (req, mut inbox) = channel();
        let t = req.request(ApprovalKind::Checkpoint, "wait");
        assert_eq!(t.try_decision(), None);
        inbox.poll();
        inbox.decide(Decision::Approved);
        assert_eq!(t.try_decision(), Some(Decision::Approved));
    }

    #[test]
    fn dropping_the_inbox_denies_pending_and_later_requests() {
        let (req, mut inbox) = channel();
        let pending = req.request(ApprovalKind::Approve, "queued");
        inbox.poll();
        drop(inbox);
        assert_eq!(pending.wait(), Decision::Denied);
        assert_eq!(
            req.request(ApprovalKind::Approve, "later").wait(),
            Decision::Denied
        );
    }

    #[test]
    fn timeout_is_a_denial() {
        let (req, _inbox) = channel();
        let t = req.request(ApprovalKind::Approve, "slow");
        assert_eq!(t.wait_timeout(Duration::from_millis(20)), Decision::Denied);
    }

    /// The requester can ask and wait but has no answering method: the only
    /// way to a decision is `ApprovalInbox::decide`, and the inbox is not
    /// `Clone`. This test pins the requester's capabilities.
    #[test]
    fn requester_is_cloneable_and_sendable_but_cannot_answer() {
        fn is_send<T: Send>() {}
        fn is_clone<T: Clone>() {}
        is_send::<ApprovalRequester>();
        is_clone::<ApprovalRequester>();
        is_send::<ApprovalTicket>();
        let (req, _inbox) = channel();
        let ticket = req.request(ApprovalKind::Approve, "x");
        // Nothing the requester or ticket does can make this Approved.
        assert_eq!(ticket.try_decision(), None);
    }

    #[test]
    fn dialog_shows_every_kind_and_buttons() {
        for (kind, text) in [
            (ApprovalKind::Approve, "Kind: Approve"),
            (ApprovalKind::Handoff, "Kind: Handoff"),
            (ApprovalKind::Checkpoint, "Kind: Checkpoint"),
        ] {
            let request = ApprovalRequest {
                id: 1,
                kind,
                message: "Open the file?".into(),
            };
            let harness = Harness::new_ui(|ui| {
                show(ui, &request);
            });
            let _ = harness.get_by_label(text);
            let _ = harness.get_by_label("Open the file?");
            let _ = harness.get_by_label("Approve");
            let _ = harness.get_by_label("Deny");
        }
    }

    #[test]
    fn clicking_deny_returns_denied() {
        let request = ApprovalRequest {
            id: 1,
            kind: ApprovalKind::Approve,
            message: "m".into(),
        };
        let mut got = None;
        let mut harness = Harness::new_ui(|ui| {
            if let Some(d) = show(ui, &request) {
                got = Some(d);
            }
        });
        harness.get_by_label("Deny").click();
        harness.run();
        drop(harness);
        assert_eq!(got, Some(Decision::Denied));
    }
}
