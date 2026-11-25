//! One audit record per action, with data minimisation: typed text is recorded by length only and
//! there is no field that could hold a password value.

use std::sync::Mutex;

use crate::action::ActionKind;
use crate::approve::Answer;

/// What became of the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Dispatched to the platform.
    Executed,
    /// Refused before anything was sent, with the reason.
    Refused(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub run_id: String,
    pub kind: ActionKind,
    /// The target id or program name; never arguments or text.
    pub target: Option<String>,
    pub outcome: Outcome,
    pub approval: Option<Answer>,
    /// Length of typed text in characters.
    pub text_len: Option<usize>,
}

pub trait AuditSink: Send + Sync {
    fn record(&self, record: AuditRecord);
}

/// Records nothing: the default of a driver that was not given a sink.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullAudit;

impl AuditSink for NullAudit {
    fn record(&self, _record: AuditRecord) {}
}

/// For tests and as a simple default.
#[derive(Debug, Default)]
pub struct MemoryAudit {
    records: Mutex<Vec<AuditRecord>>,
}

impl MemoryAudit {
    pub fn records(&self) -> Vec<AuditRecord> {
        self.records.lock().map(|r| r.clone()).unwrap_or_default()
    }
}

impl AuditSink for MemoryAudit {
    fn record(&self, record: AuditRecord) {
        if let Ok(mut r) = self.records.lock() {
            r.push(record);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_sink_keeps_records_in_order() {
        let a = MemoryAudit::default();
        for i in 0..2 {
            a.record(AuditRecord {
                run_id: "r".into(),
                kind: ActionKind::Type,
                target: Some(format!("n{i}")),
                outcome: Outcome::Executed,
                approval: None,
                text_len: Some(3),
            });
        }
        let r = a.records();
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].target.as_deref(), Some("n1"));
        assert_eq!(r[0].text_len, Some(3));
    }
}
