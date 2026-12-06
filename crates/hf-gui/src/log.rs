//! The run log shown in the status window: a bounded, in-memory ring buffer of the last
//! [`LOG_CAPACITY`] log lines. The tracing layer in `handsfree` feeds it with [`log_push`]; the GUI
//! reads it with [`log_snapshot`].
//!
//! Only what is safe to show is kept: the level, the message and the run id. A message is cut at
//! [`MAX_MESSAGE_CHARS`] and control characters become spaces. Nothing a step typed or read is ever
//! put here: the layer records the log message and an `error` field only, and the project's logging
//! rule already forbids secrets and screen content in logs.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::SystemTime;

/// How many lines the ring keeps; the oldest are dropped.
pub const LOG_CAPACITY: usize = 500;
/// The longest message kept, in characters; more is cut with an ellipsis.
pub const MAX_MESSAGE_CHARS: usize = 300;

/// The severity of a log line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Very detailed.
    Trace,
    /// Debugging detail.
    Debug,
    /// Normal events.
    Info,
    /// Something is wrong but handsfree goes on.
    Warn,
    /// A failure.
    Error,
}

impl LogLevel {
    /// The level as upper-case text, as in the log.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

/// One line of the run log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    /// When it was logged.
    pub at: SystemTime,
    /// Its severity.
    pub level: LogLevel,
    /// The run id of the process, or empty outside a run span.
    pub run_id: String,
    /// The message, already cut and cleaned.
    pub message: String,
}

impl LogLine {
    /// A line; the message is cut at [`MAX_MESSAGE_CHARS`] and cleaned.
    #[must_use]
    pub fn new(at: SystemTime, level: LogLevel, run_id: &str, message: &str) -> Self {
        Self {
            at,
            level,
            run_id: run_id.to_string(),
            message: crate::overlay::clamp_text(message, MAX_MESSAGE_CHARS),
        }
    }

    /// `HH:MM:SS LEVEL message` (UTC).
    #[must_use]
    pub fn text(&self) -> String {
        let secs = self
            .at
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let day = secs % 86_400;
        format!(
            "{:02}:{:02}:{:02} {:<5} {}",
            day / 3600,
            day % 3600 / 60,
            day % 60,
            self.level.as_str(),
            self.message
        )
    }
}

/// A ring of at most `capacity` lines: pushing onto a full ring drops the oldest.
#[derive(Debug)]
pub struct LogRing {
    lines: VecDeque<LogLine>,
    capacity: usize,
}

impl LogRing {
    /// An empty ring that keeps at most `capacity` lines (at least one).
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            capacity: capacity.max(1),
        }
    }

    /// Add a line, dropping the oldest when full.
    pub fn push(&mut self, line: LogLine) {
        while self.lines.len() >= self.capacity {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    /// The lines, oldest first.
    #[must_use]
    pub fn snapshot(&self) -> Vec<LogLine> {
        self.lines.iter().cloned().collect()
    }

    /// Drop every line.
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    /// How many lines are kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether the ring is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// The process-wide ring the status window shows.
static RING: Mutex<Option<LogRing>> = Mutex::new(None);

/// Add a line to the process-wide run log (called by the tracing layer).
pub fn log_push(line: LogLine) {
    let mut ring = RING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    ring.get_or_insert_with(|| LogRing::new(LOG_CAPACITY))
        .push(line);
}

/// The process-wide run log, oldest line first.
#[must_use]
pub fn log_snapshot() -> Vec<LogLine> {
    RING.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_ref()
        .map_or_else(Vec::new, LogRing::snapshot)
}

/// Empty the process-wide run log.
pub fn log_clear() {
    if let Some(ring) = RING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_mut()
    {
        ring.clear();
    }
}

/// The lines as the status window shows them, one per line, for the clipboard.
#[must_use]
pub fn lines_text(lines: &[LogLine]) -> String {
    lines
        .iter()
        .map(LogLine::text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Tests that use the process-wide log take this lock, so one does not clear it under another.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;
