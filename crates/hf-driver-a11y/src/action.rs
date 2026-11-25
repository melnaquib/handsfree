//! Action requests and their results. The only way to act is `A11yDriver::execute`.

use serde::Serialize;

use crate::id::{NodeId, WindowId};

/// What an action does, without its arguments. Policy and audit work on kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ActionKind {
    Focus,
    /// Close a window.
    CloseWindow,
    Invoke,
    SetValue,
    Click,
    Type,
    Launch,
    Open,
    Approve,
    Handoff,
    Checkpoint,
}

impl ActionKind {
    /// Every kind, in a fixed order.
    pub const ALL: [ActionKind; 11] = [
        ActionKind::Focus,
        ActionKind::CloseWindow,
        ActionKind::Invoke,
        ActionKind::SetValue,
        ActionKind::Click,
        ActionKind::Type,
        ActionKind::Launch,
        ActionKind::Open,
        ActionKind::Approve,
        ActionKind::Handoff,
        ActionKind::Checkpoint,
    ];

    /// Stable lower-case name used in audit records.
    pub fn name(self) -> &'static str {
        match self {
            ActionKind::Focus => "focus",
            ActionKind::CloseWindow => "close_window",
            ActionKind::Invoke => "invoke",
            ActionKind::SetValue => "set_value",
            ActionKind::Click => "click",
            ActionKind::Type => "type",
            ActionKind::Launch => "launch",
            ActionKind::Open => "open",
            ActionKind::Approve => "approve",
            ActionKind::Handoff => "handoff",
            ActionKind::Checkpoint => "checkpoint",
        }
    }
}

/// What to focus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusTarget {
    Window(WindowId),
    Node(NodeId),
}

/// A request to act. `expect_window` names the window the caller believes owns the node; a node
/// owned by another window is refused as foreign.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Focus {
        target: FocusTarget,
        expect_window: Option<WindowId>,
    },
    /// Close one window: press its Close button, else ask the platform to close it.
    CloseWindow {
        window: WindowId,
    },
    Invoke {
        node: NodeId,
        name: String,
        expect_window: Option<WindowId>,
    },
    SetValue {
        node: NodeId,
        value: String,
        expect_window: Option<WindowId>,
    },
    Click {
        node: NodeId,
        expect_window: Option<WindowId>,
    },
    Type {
        /// `None` types into the focused field.
        node: Option<NodeId>,
        text: String,
        expect_window: Option<WindowId>,
    },
    Launch {
        program: String,
        args: Vec<String>,
    },
    Open {
        target: String,
    },
    Approve {
        message: String,
    },
    Handoff {
        message: String,
    },
    Checkpoint {
        message: String,
    },
}

impl Action {
    pub fn kind(&self) -> ActionKind {
        match self {
            Action::Focus { .. } => ActionKind::Focus,
            Action::CloseWindow { .. } => ActionKind::CloseWindow,
            Action::Invoke { .. } => ActionKind::Invoke,
            Action::SetValue { .. } => ActionKind::SetValue,
            Action::Click { .. } => ActionKind::Click,
            Action::Type { .. } => ActionKind::Type,
            Action::Launch { .. } => ActionKind::Launch,
            Action::Open { .. } => ActionKind::Open,
            Action::Approve { .. } => ActionKind::Approve,
            Action::Handoff { .. } => ActionKind::Handoff,
            Action::Checkpoint { .. } => ActionKind::Checkpoint,
        }
    }
}

/// Whether the platform confirmed the effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verified {
    /// Read back and confirmed.
    True,
    /// Read back and it did not match.
    False,
    /// The platform cannot confirm (for example a password field, or no focus readback).
    Unverifiable,
    /// Nothing to verify (for example an approval).
    NotApplicable,
}

/// What happened. `dispatched` and `verified` are separate: sending is not succeeding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionResult {
    pub dispatched: bool,
    pub verified: Verified,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
}

impl ActionResult {
    pub fn dispatched(verified: Verified) -> Self {
        Self {
            dispatched: true,
            verified,
            reason: None,
            pid: None,
        }
    }

    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    pub fn with_pid(mut self, pid: u32) -> Self {
        self.pid = Some(pid);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_matches_variant() {
        let n = NodeId::new(1, "n1");
        assert_eq!(
            Action::Click {
                node: n.clone(),
                expect_window: None
            }
            .kind(),
            ActionKind::Click
        );
        assert_eq!(
            Action::Type {
                node: None,
                text: "x".into(),
                expect_window: None
            }
            .kind(),
            ActionKind::Type
        );
        assert_eq!(
            Action::Handoff {
                message: "m".into()
            }
            .kind(),
            ActionKind::Handoff
        );
    }

    #[test]
    fn all_kinds_have_unique_names() {
        let mut names: Vec<_> = ActionKind::ALL.iter().map(|k| k.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ActionKind::ALL.len());
    }

    #[test]
    fn result_builders() {
        let r = ActionResult::dispatched(Verified::Unverifiable)
            .with_reason("password")
            .with_pid(7);
        assert!(r.dispatched);
        assert_eq!(r.verified, Verified::Unverifiable);
        assert_eq!(r.reason.as_deref(), Some("password"));
        assert_eq!(r.pid, Some(7));
    }
}
