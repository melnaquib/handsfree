//! Logging: everything goes to standard error and carries a run id.
//!
//! Standard output is reserved for MCP protocol bytes when stdio is served
//! (NFR-001), so nothing here may ever write to it.

use crate::error::StartError;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::Subscriber;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::EnvFilter;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Identifies one launch of the process. Hex text: `<pid>-<nanos>-<seq>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunId(String);

impl RunId {
    /// A new id from the process id, the clock and a process-wide counter.
    #[must_use]
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let seq = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        Self(format!("{:x}-{nanos:x}-{seq:x}", std::process::id()))
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for RunId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where production logs go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogTarget {
    /// Standard error, the only production target.
    Stderr,
}

/// The production log target. Always standard error.
#[must_use]
pub const fn writer_target() -> LogTarget {
    LogTarget::Stderr
}

/// The root span carrying the run id. Records emitted inside it, or inside a
/// task instrumented with it, show `run{run_id=...}` (plain text format).
///
/// Records from inside pmcp do not carry it: pmcp's logging is not
/// configurable and the owner chose to leave it alone.
#[must_use]
pub fn root_span(run_id: &RunId) -> tracing::Span {
    tracing::info_span!("run", run_id = %run_id)
}

/// A plain-text subscriber writing to `make_writer`, filtered by `RUST_LOG`
/// (default `info`).
pub fn subscriber<W>(make_writer: W) -> impl Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_writer(make_writer)
        .with_ansi(false)
        .with_env_filter(filter)
        .finish()
}

/// Install the global subscriber on `make_writer`. Tests use this with a
/// buffer; production calls [`init`].
///
/// # Errors
/// [`StartError::Server`] when a global subscriber is already installed.
pub fn init_with_writer<W>(run_id: &RunId, make_writer: W) -> Result<(), StartError>
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    tracing::subscriber::set_global_default(subscriber(make_writer))
        .map_err(|e| StartError::Server(format!("logging already initialised: {e}")))?;
    root_span(run_id).in_scope(|| tracing::info!("handsfree starting"));
    Ok(())
}

/// Install the production logger: standard error only, never standard output,
/// which belongs to MCP.
///
/// Only the run id, addresses, ports and error text may be logged. Never log
/// environment values, arguments' contents beyond the rejected name, or
/// anything that could be a secret.
///
/// # Errors
/// [`StartError::Server`] when a global subscriber is already installed.
pub fn init(run_id: &RunId) -> Result<(), StartError> {
    match writer_target() {
        LogTarget::Stderr => init_with_writer(run_id, std::io::stderr),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_differ() {
        assert_ne!(RunId::new(), RunId::new());
    }

    #[test]
    fn id_is_lowercase_hex_parts() {
        let id = RunId::new();
        let parts: Vec<&str> = id.as_str().split('-').collect();
        assert_eq!(parts.len(), 3);
        for p in parts {
            assert!(!p.is_empty());
            assert!(p
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
        }
        assert_eq!(id.to_string(), id.as_str());
    }

    #[test]
    fn production_target_is_stderr() {
        assert_eq!(writer_target(), LogTarget::Stderr);
    }
}
