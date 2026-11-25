//! Approve, handoff and checkpoint: ops that ask the human. They always go to the approver,
//! whatever the policy says about other kinds: a policy `Allow` can never turn them into a
//! self-grant. Only [`Answer::Grant`](crate::approve::Answer::Grant) from the approver succeeds.

use crate::action::{Action, ActionKind, ActionResult, Verified};

/// The kinds that exist to ask the human.
pub fn is_approval_kind(kind: ActionKind) -> bool {
    matches!(
        kind,
        ActionKind::Approve | ActionKind::Handoff | ActionKind::Checkpoint
    )
}

/// The result when the human granted. Nothing is verified because nothing was done to the
/// desktop; the grant itself is the outcome.
pub fn granted(action: &Action) -> ActionResult {
    let what = match action.kind() {
        ActionKind::Handoff => "the human took over and handed back",
        ActionKind::Checkpoint => "the human confirmed the checkpoint",
        _ => "the human approved",
    };
    ActionResult::dispatched(Verified::NotApplicable).with_reason(what)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_ops_are_approval_kinds() {
        let n = ActionKind::ALL
            .iter()
            .filter(|k| is_approval_kind(**k))
            .count();
        assert_eq!(n, 3);
        assert!(!is_approval_kind(ActionKind::Click));
    }

    #[test]
    fn granted_is_not_applicable() {
        let r = granted(&Action::Approve {
            message: "m".into(),
        });
        assert!(r.dispatched);
        assert_eq!(r.verified, Verified::NotApplicable);
    }
}
