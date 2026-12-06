//! The clipboard steps called as the driver's methods, with fakes in place of the system.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use pmcp::RequestHandlerExtra;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hf_driver::StepError;
use hf_driver_a11y::*;

#[derive(Debug, Default)]
struct Mem(Arc<Mutex<Option<String>>>);
impl Clipboard for Mem {
    fn get_text(&mut self) -> Result<Option<String>, ClipError> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn set_text(&mut self, t: &str) -> Result<(), ClipError> {
        *self.0.lock().unwrap() = Some(t.into());
        Ok(())
    }
}

#[derive(Debug, Default)]
struct Keys(Arc<Mutex<Vec<Chord>>>);
impl KeySender for Keys {
    fn send(&self, c: &Chord) -> Result<(), ClipError> {
        self.0.lock().unwrap().push(c.clone());
        Ok(())
    }
}

type Text = Arc<Mutex<Option<String>>>;
type Sent = Arc<Mutex<Vec<Chord>>>;

fn driver_with(keys: Box<dyn KeySender>) -> (A11yDriver, Text) {
    let mem = Mem::default();
    let text = mem.0.clone();
    let port = ClipboardPort::new(Box::new(mem), keys).with_delay(|_| Duration::ZERO);
    (A11yDriver::with_clipboard(port), text)
}

fn driver() -> (A11yDriver, Text, Sent) {
    let keys = Keys::default();
    let sent = keys.0.clone();
    let (d, text) = driver_with(Box::new(keys));
    (d, text, sent)
}

fn copy_input(text: &str) -> ClipboardCopyStepInput {
    serde_json::from_value(serde_json::json!({ "text": text })).unwrap()
}

fn paste_input(v: serde_json::Value) -> ClipboardPasteStepInput {
    serde_json::from_value(v).unwrap()
}

#[tokio::test]
async fn copy_sets_the_clipboard() {
    let (d, text, _) = driver();
    let out = d
        .clipboard_copy(copy_input("hello"), RequestHandlerExtra::default())
        .await
        .unwrap();
    assert!(out.dispatched);
    assert_eq!(text.lock().unwrap().as_deref(), Some("hello"));
}

#[tokio::test]
async fn paste_sends_the_given_chord_and_restores() {
    let (d, text, sent) = driver();
    d.clipboard_copy(copy_input("before"), RequestHandlerExtra::default())
        .await
        .unwrap();
    let input = paste_input(serde_json::json!({"text": "hi", "chord": "ctrl+shift+v"}));
    let out = d
        .clipboard_paste(input, RequestHandlerExtra::default())
        .await
        .unwrap();
    assert_eq!(
        out,
        ClipboardPasteStepOutput {
            dispatched: true,
            restored: true
        }
    );
    assert_eq!(text.lock().unwrap().as_deref(), Some("before"));
    assert_eq!(sent.lock().unwrap()[0], "ctrl+shift+v".parse().unwrap());
}

#[tokio::test]
async fn paste_defaults_to_ctrl_v() {
    let (d, _, sent) = driver();
    d.clipboard_paste(
        paste_input(serde_json::json!({"text": "hi"})),
        RequestHandlerExtra::default(),
    )
    .await
    .unwrap();
    assert_eq!(sent.lock().unwrap()[0], DEFAULT_CHORD.parse().unwrap());
}

#[tokio::test]
async fn an_oversized_text_is_bad_args() {
    let (d, text, _) = driver();
    let big = "x".repeat(MAX_TEXT_BYTES + 1);
    assert!(matches!(
        d.clipboard_copy(copy_input(&big), RequestHandlerExtra::default())
            .await,
        Err(StepError::BadArgs(_))
    ));
    assert!(text.lock().unwrap().is_none());
}

#[tokio::test]
async fn without_key_input_paste_fails_and_the_clipboard_is_restored() {
    let (d, text) = driver_with(Box::new(NoKeys));
    d.clipboard_copy(copy_input("before"), RequestHandlerExtra::default())
        .await
        .unwrap();
    let err = d
        .clipboard_paste(
            paste_input(serde_json::json!({"text": "hi"})),
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("no paste was made"));
    assert_eq!(text.lock().unwrap().as_deref(), Some("before"));
}
