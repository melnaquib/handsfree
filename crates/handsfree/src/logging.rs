//! Logging: everything goes to standard error and carries a run id.
//!
//! Standard output is reserved for MCP protocol bytes when stdio is served
//! (NFR-001), so nothing here may ever write to it.

use crate::error::StartError;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::field::{Field, Visit};
use tracing::span::Attributes;
use tracing::{Event, Subscriber};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{EnvFilter, Layer};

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

/// The run id stored on a span that has a `run_id` field.
struct RunIdField(String);

/// Collects what the status window may show of an event or span: the message, an `error` field and
/// a `run_id` field. Every other field is ignored on purpose (no secrets, nothing a step typed).
#[derive(Default)]
struct Shown {
    message: String,
    error: Option<String>,
    run_id: Option<String>,
}

impl Visit for Shown {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "message" => self.message = value.to_string(),
            "error" => self.error = Some(value.to_string()),
            "run_id" => self.run_id = Some(value.to_string()),
            _ => {}
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        match field.name() {
            "message" => self.message = format!("{value:?}"),
            "error" => self.error = Some(format!("{value:?}")),
            "run_id" => self.run_id = Some(format!("{value:?}")),
            _ => {}
        }
    }
}

/// Feeds the status window's bounded run log (`hf_gui::log_push`). Without the `gui` feature it
/// records nothing and is not installed.
pub struct RingLayer;

impl<S> Layer<S> for RingLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &tracing::span::Id, ctx: Context<'_, S>) {
        let mut shown = Shown::default();
        attrs.record(&mut shown);
        if let (Some(run_id), Some(span)) = (shown.run_id, ctx.span(id)) {
            span.extensions_mut().insert(RunIdField(run_id));
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let mut shown = Shown::default();
        event.record(&mut shown);
        let run_id = ctx
            .event_scope(event)
            .and_then(|scope| {
                scope
                    .from_root()
                    .find_map(|span| span.extensions().get::<RunIdField>().map(|r| r.0.clone()))
            })
            .unwrap_or_default();
        let mut message = shown.message;
        if let Some(error) = shown.error {
            message = format!("{message}: {error}");
        }
        push_to_status(*event.metadata().level(), &run_id, &message);
    }
}

#[cfg(feature = "gui")]
fn push_to_status(level: tracing::Level, run_id: &str, message: &str) {
    let level = match level {
        tracing::Level::TRACE => hf_gui::LogLevel::Trace,
        tracing::Level::DEBUG => hf_gui::LogLevel::Debug,
        tracing::Level::INFO => hf_gui::LogLevel::Info,
        tracing::Level::WARN => hf_gui::LogLevel::Warn,
        tracing::Level::ERROR => hf_gui::LogLevel::Error,
    };
    hf_gui::log_push(hf_gui::LogLine::new(
        SystemTime::now(),
        level,
        run_id,
        message,
    ));
}

#[cfg(not(feature = "gui"))]
fn push_to_status(_: tracing::Level, _: &str, _: &str) {}

/// A plain-text subscriber writing to `make_writer`, filtered by `RUST_LOG`
/// (default `info`). With the `gui` feature it also feeds the status window's run log.
pub fn subscriber<W>(make_writer: W) -> impl Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let ring = cfg!(feature = "gui").then_some(RingLayer);
    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(make_writer)
                .with_ansi(false),
        )
        .with(ring)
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

    #[cfg(feature = "gui")]
    #[test]
    fn the_run_log_gets_message_level_and_run_id_and_nothing_else() {
        let subscriber = tracing_subscriber::registry().with(RingLayer);
        let id = RunId::new();
        tracing::subscriber::with_default(subscriber, || {
            root_span(&id).in_scope(|| {
                tracing::warn!(secret = "typed-text-must-not-show", "status layer test");
                tracing::error!(error = "disk full", "status layer failure");
            });
            tracing::info!("status layer outside a run");
        });
        let lines = hf_gui::log_snapshot();
        let find = |text: &str| {
            lines
                .iter()
                .find(|l| l.message.starts_with(text))
                .unwrap_or_else(|| panic!("no line {text}"))
                .clone()
        };
        let warn = find("status layer test");
        assert_eq!(warn.level, hf_gui::LogLevel::Warn);
        assert_eq!(warn.run_id, id.as_str());
        assert!(!warn.message.contains("typed-text"), "{}", warn.message);
        let failure = find("status layer failure");
        assert_eq!(failure.message, "status layer failure: disk full");
        assert_eq!(find("status layer outside a run").run_id, "");
    }

    #[test]
    fn production_target_is_stderr() {
        assert_eq!(writer_target(), LogTarget::Stderr);
    }
}
