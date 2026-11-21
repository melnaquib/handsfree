//! Every handsfree record carries the run id; nothing leaks; stderr only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use handsfree::logging::{
    init_with_writer, root_span, subscriber, writer_target, LogTarget, RunId,
};
use std::io::Write;
use std::sync::{Arc, Mutex};
use tracing::Instrument;

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Buf {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Buf {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn capture() -> (Buf, tracing::subscriber::DefaultGuard) {
    let buf = Buf::default();
    let w = buf.clone();
    let guard = tracing::subscriber::set_default(subscriber(move || w.clone()));
    (buf, guard)
}

#[tokio::test]
async fn every_record_has_the_run_id_including_spawned_tasks() {
    let (buf, _guard) = capture();
    let id = RunId::new();
    let span = root_span(&id);

    span.in_scope(|| tracing::info!("from the main thread"));
    tokio::spawn(
        async {
            tracing::info!("from a spawned task");
            tracing::warn!("a warning too");
        }
        .instrument(span.clone()),
    )
    .await
    .unwrap();

    let text = buf.text();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    for line in lines {
        assert!(line.contains(id.as_str()), "missing run id: {line}");
    }
}

#[tokio::test]
async fn no_secret_reaches_the_logs() {
    const SECRET: &str = "s3cr3t-sentinel-value";
    std::env::set_var("HF_TEST_SECRET", SECRET);
    let (buf, _guard) = capture();
    let id = RunId::new();
    root_span(&id).in_scope(|| {
        tracing::info!(addr = "127.0.0.1:1", "handsfree starting");
        let err = handsfree::StartError::UnknownArgument("--nope".into());
        tracing::error!(error = %err, "start failed");
    });
    assert!(!buf.text().contains(SECRET));
    assert!(buf.text().contains("--nope"));
}

#[test]
fn production_logs_go_to_stderr_only() {
    assert_eq!(writer_target(), LogTarget::Stderr);
    // The only global install in this test binary: records go to the buffer
    // we gave it and nowhere else.
    let buf = Buf::default();
    let w = buf.clone();
    init_with_writer(&RunId::new(), move || w.clone()).unwrap();
    tracing::info!("after init");
    assert!(buf.text().contains("handsfree starting"));
    assert!(buf.text().contains("after init"));
}
