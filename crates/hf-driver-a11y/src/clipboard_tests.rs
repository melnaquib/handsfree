#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use hf_driver::StepError;

use super::*;

type Shared = Arc<Mutex<Option<String>>>;

/// An in-memory clipboard.
#[derive(Debug, Clone, Default)]
struct FakeClip {
    text: Shared,
    fail_get: bool,
    fail_set: bool,
}

impl Clipboard for FakeClip {
    fn get_text(&mut self) -> Result<Option<String>, ClipError> {
        if self.fail_get {
            return Err(ClipError::new("no clipboard"));
        }
        Ok(self.text.lock().unwrap().clone())
    }
    fn set_text(&mut self, text: &str) -> Result<(), ClipError> {
        if self.fail_set {
            return Err(ClipError::new("refused"));
        }
        *self.text.lock().unwrap() = Some(text.to_owned());
        Ok(())
    }
}

/// Records the chords; can fail, or change the clipboard as another program would.
#[derive(Debug, Clone, Default)]
struct FakeKeys {
    sent: Arc<Mutex<Vec<Chord>>>,
    fail: bool,
    overwrite: Option<(Shared, String)>,
}

impl KeySender for FakeKeys {
    fn send(&self, chord: &Chord) -> Result<(), ClipError> {
        self.sent.lock().unwrap().push(chord.clone());
        if let Some((clip, text)) = &self.overwrite {
            *clip.lock().unwrap() = Some(text.clone());
        }
        if self.fail {
            return Err(ClipError::new("no keys"));
        }
        Ok(())
    }
}

fn no_delay(_len: usize) -> Duration {
    Duration::ZERO
}

fn port(clip: &FakeClip, keys: &FakeKeys) -> ClipboardPort {
    ClipboardPort::new(Box::new(clip.clone()), Box::new(keys.clone())).with_delay(no_delay)
}

fn with(text: &str) -> FakeClip {
    let clip = FakeClip::default();
    *clip.text.lock().unwrap() = Some(text.to_owned());
    clip
}

fn contents(clip: &FakeClip) -> Option<String> {
    clip.text.lock().unwrap().clone()
}

// ---- chord ----

#[test]
fn a_chord_is_parsed_without_regard_to_case_and_space() {
    let c: Chord = " Ctrl+Shift+V ".parse().unwrap();
    assert_eq!((c.ctrl, c.shift, c.alt, c.meta), (true, true, false, false));
    assert_eq!(c.key, "v");
    let c: Chord = "shift+insert".parse().unwrap();
    assert_eq!((c.shift, c.key.as_str()), (true, "insert"));
    let c: Chord = "super+alt+7".parse().unwrap();
    assert_eq!((c.meta, c.alt, c.key.as_str()), (true, true, "7"));
}

#[test]
fn a_bad_chord_is_refused() {
    for bad in [
        "",
        "ctrl+",
        "+v",
        "ctrl+vv",
        "hyper+v",
        "ctrl+ctrl",
        "ctrl+shift",
        "v+ctrl",
        "ctrl+!",
    ] {
        assert!(bad.parse::<Chord>().is_err(), "{bad:?}");
    }
}

// ---- delay ----

#[test]
fn the_restore_delay_has_a_minimum_grows_and_has_a_maximum() {
    assert_eq!(restore_delay(0), RESTORE_MIN);
    assert!(restore_delay(100_000) > restore_delay(1_000));
    assert_eq!(restore_delay(MAX_TEXT_BYTES), RESTORE_MAX);
    assert_eq!(restore_delay(usize::MAX), RESTORE_MAX);
}

// ---- copy ----

#[test]
fn copy_sets_the_text_exactly() {
    let clip = FakeClip::default();
    let p = port(&clip, &FakeKeys::default());
    let text = "line1\n\ttab \u{e9}\u{1f600}";
    p.copy(text).unwrap();
    assert_eq!(contents(&clip).as_deref(), Some(text));
    p.copy("").unwrap();
    assert_eq!(contents(&clip).as_deref(), Some(""));
}

#[test]
fn copy_over_the_limit_is_refused_and_leaves_the_clipboard() {
    let clip = with("keep");
    let p = port(&clip, &FakeKeys::default());
    let big = "x".repeat(MAX_TEXT_BYTES + 1);
    assert!(matches!(p.copy(&big), Err(StepError::BadArgs(_))));
    assert_eq!(contents(&clip).as_deref(), Some("keep"));
    p.copy(&"x".repeat(MAX_TEXT_BYTES)).unwrap();
}

#[test]
fn a_refusing_clipboard_gives_a_failed_error_without_the_text() {
    let clip = FakeClip {
        fail_set: true,
        ..Default::default()
    };
    let err = port(&clip, &FakeKeys::default())
        .copy("s3cret")
        .unwrap_err();
    assert!(matches!(err, StepError::Failed(_)));
    assert!(!err.to_string().contains("s3cret"));
    assert!(err.to_string().contains("refused"));
}

// ---- paste ----

#[test]
fn paste_sets_sends_ctrl_v_and_restores() {
    let clip = with("before");
    let keys = FakeKeys::default();
    let out = port(&clip, &keys).paste("hello", None).unwrap();
    assert_eq!(
        out,
        PasteOutcome {
            dispatched: true,
            restored: true
        }
    );
    assert_eq!(contents(&clip).as_deref(), Some("before"));
    let sent = keys.sent.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0], "ctrl+v".parse().unwrap());
}

#[test]
fn paste_sends_the_chord_the_caller_gave() {
    let keys = FakeKeys::default();
    port(&with("b"), &keys)
        .paste("hello", Some("ctrl+shift+v"))
        .unwrap();
    assert_eq!(
        keys.sent.lock().unwrap()[0],
        "ctrl+shift+v".parse().unwrap()
    );
}

#[test]
fn the_app_sees_the_text_when_the_chord_is_sent() {
    let clip = with("before");
    let seen: Shared = Arc::default();
    #[derive(Debug)]
    struct Peek(Shared, Shared);
    impl KeySender for Peek {
        fn send(&self, _: &Chord) -> Result<(), ClipError> {
            *self.1.lock().unwrap() = self.0.lock().unwrap().clone();
            Ok(())
        }
    }
    let p = ClipboardPort::new(
        Box::new(clip.clone()),
        Box::new(Peek(clip.text.clone(), seen.clone())),
    )
    .with_delay(no_delay);
    p.paste("hello", None).unwrap();
    assert_eq!(seen.lock().unwrap().as_deref(), Some("hello"));
}

#[test]
fn paste_with_no_previous_text_does_not_restore() {
    let clip = FakeClip::default();
    let out = port(&clip, &FakeKeys::default())
        .paste("hello", None)
        .unwrap();
    assert_eq!(
        out,
        PasteOutcome {
            dispatched: true,
            restored: false
        }
    );
    assert_eq!(contents(&clip).as_deref(), Some("hello"));
}

#[test]
fn paste_with_an_unreadable_clipboard_still_pastes_and_does_not_restore() {
    let clip = FakeClip {
        fail_get: true,
        ..Default::default()
    };
    let keys = FakeKeys::default();
    let out = port(&clip, &keys).paste("hello", None).unwrap();
    assert_eq!(
        out,
        PasteOutcome {
            dispatched: true,
            restored: false
        }
    );
    assert_eq!(keys.sent.lock().unwrap().len(), 1);
}

#[test]
fn a_newer_clipboard_is_never_overwritten_by_the_restore() {
    let clip = with("before");
    let keys = FakeKeys {
        overwrite: Some((clip.text.clone(), "newer".into())),
        ..Default::default()
    };
    let out = port(&clip, &keys).paste("hello", None).unwrap();
    assert_eq!(
        out,
        PasteOutcome {
            dispatched: true,
            restored: false
        }
    );
    assert_eq!(contents(&clip).as_deref(), Some("newer"));
}

#[test]
fn a_failed_chord_restores_and_says_no_paste_was_made() {
    let clip = with("before");
    let keys = FakeKeys {
        fail: true,
        ..Default::default()
    };
    let err = port(&clip, &keys).paste("hello", None).unwrap_err();
    assert!(matches!(err, StepError::Failed(_)));
    let msg = err.to_string();
    assert!(msg.contains("no paste was made"), "{msg}");
    assert!(!msg.contains("hello"));
    assert_eq!(contents(&clip).as_deref(), Some("before"));
}

#[test]
fn a_refused_set_leaves_the_clipboard_and_sends_no_keys() {
    let clip = FakeClip {
        fail_set: true,
        ..with("before")
    };
    let keys = FakeKeys::default();
    assert!(port(&clip, &keys).paste("hello", None).is_err());
    assert!(keys.sent.lock().unwrap().is_empty());
    assert_eq!(contents(&clip).as_deref(), Some("before"));
}

#[test]
fn a_bad_chord_or_a_big_text_is_refused_before_the_clipboard_is_touched() {
    let clip = with("before");
    let keys = FakeKeys::default();
    let p = port(&clip, &keys);
    assert!(matches!(
        p.paste("hello", Some("nope")),
        Err(StepError::BadArgs(_))
    ));
    let big = "x".repeat(MAX_TEXT_BYTES + 1);
    assert!(matches!(p.paste(&big, None), Err(StepError::BadArgs(_))));
    assert!(keys.sent.lock().unwrap().is_empty());
    assert_eq!(contents(&clip).as_deref(), Some("before"));
}

#[test]
fn restore_is_byte_for_byte() {
    let before = "a\r\nb\u{0}c \u{1f600}";
    let clip = with(before);
    port(&clip, &FakeKeys::default())
        .paste("hello", None)
        .unwrap();
    assert_eq!(contents(&clip).as_deref(), Some(before));
}

#[test]
fn the_default_key_sender_reports_that_there_is_no_key_input_yet() {
    let err = NoKeys.send(&"ctrl+v".parse().unwrap()).unwrap_err();
    assert!(err.to_string().contains("key input"));
}
