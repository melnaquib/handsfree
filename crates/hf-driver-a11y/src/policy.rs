//! What may run. The default for every action kind is to ask the human.

use std::collections::BTreeMap;
use std::time::Duration;

use hf_driver::ApprovalMode;

use crate::action::ActionKind;
use crate::approve::APPROVAL_TIMEOUT;

/// The host's rule for one action kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// Run without asking (only the host builds policies, never the model).
    Allow,
    /// Ask the approver first.
    Ask,
    /// Never run.
    Deny,
}

/// Rules per action kind. Anything not set is `Ask`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    rules: BTreeMap<ActionKind, Rule>,
    sequence: ApprovalMode,
    timeout: Duration,
}

impl Default for Policy {
    /// Every kind asks, sequences are approved at the start, and an approval waits
    /// [`APPROVAL_TIMEOUT`].
    fn default() -> Self {
        Self {
            rules: BTreeMap::new(),
            sequence: ApprovalMode::default(),
            timeout: APPROVAL_TIMEOUT,
        }
    }
}

impl Policy {
    /// Set the rule for one kind.
    pub fn with(mut self, kind: ActionKind, rule: Rule) -> Self {
        self.rules.insert(kind, rule);
        self
    }

    /// How a sequence of ops is approved unless the caller asks for stricter. `AtStart` unless set.
    #[must_use]
    pub fn with_sequence_approval(mut self, mode: ApprovalMode) -> Self {
        self.sequence = mode;
        self
    }

    /// How long an approval waits for the human before it counts as denied. The host reads this
    /// from its settings; the default is [`APPROVAL_TIMEOUT`] (120 seconds).
    #[must_use]
    pub fn with_approval_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The configured approval timeout.
    pub fn approval_timeout(&self) -> Duration {
        self.timeout
    }

    /// The configured approval mode for sequences.
    pub fn sequence_approval(&self) -> ApprovalMode {
        self.sequence
    }

    /// The rule for `kind`; `Ask` unless set.
    pub fn rule(&self, kind: ActionKind) -> Rule {
        self.rules.get(&kind).copied().unwrap_or(Rule::Ask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_asks_for_every_kind() {
        let p = Policy::default();
        for k in ActionKind::ALL {
            assert_eq!(p.rule(k), Rule::Ask, "{k:?}");
        }
    }

    #[test]
    fn the_approval_timeout_defaults_to_120_seconds_and_can_be_set() {
        assert_eq!(
            Policy::default().approval_timeout(),
            Duration::from_secs(120)
        );
        let p = Policy::default().with_approval_timeout(Duration::from_secs(5));
        assert_eq!(p.approval_timeout(), Duration::from_secs(5));
    }

    #[test]
    fn override_applies_to_one_kind_only() {
        let p = Policy::default()
            .with(ActionKind::Focus, Rule::Allow)
            .with(ActionKind::Launch, Rule::Deny);
        assert_eq!(p.rule(ActionKind::Focus), Rule::Allow);
        assert_eq!(p.rule(ActionKind::Launch), Rule::Deny);
        assert_eq!(p.rule(ActionKind::Click), Rule::Ask);
    }
}
