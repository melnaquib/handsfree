use super::*;
use crate::doctor::{EXTENSION_JS, EXTENSION_UUID, METADATA_JSON};
use std::sync::Mutex;

/// Records every command and answers with a fixed result.
pub(crate) struct Recorder {
    pub calls: Mutex<Vec<(String, Vec<String>)>>,
    pub fail: Mutex<Option<String>>,
}

impl Recorder {
    pub fn ok() -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            fail: Mutex::new(None),
        }
    }
    pub fn failing(msg: &str) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            fail: Mutex::new(Some(msg.to_string())),
        }
    }
}

impl CommandRunner for &Recorder {
    fn run(&self, program: &str, args: &[String]) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap()
            .push((program.to_string(), args.to_vec()));
        match self.fail.lock().unwrap().clone() {
            Some(msg) => Err(msg),
            None => Ok(()),
        }
    }
}

#[test]
fn rect_needs_a_positive_size() {
    assert!(Rect::new(0, 0, 1, 1).is_ok());
    assert!(Rect::new(-5, -5, 10, 10).is_ok());
    for (w, h) in [(0, 5), (5, 0), (-1, 5), (5, -1)] {
        assert_eq!(
            Rect::new(1, 2, w, h).unwrap_err(),
            HighlightError::EmptyRect { w, h }
        );
    }
}

#[test]
fn show_builds_the_gdbus_call() {
    let rec = Recorder::ok();
    let client = GdbusHighlighter::new(&rec);
    client.show(Rect::new(10, -20, 300, 40).unwrap()).unwrap();
    let calls = rec.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "gdbus");
    let args = calls[0].1.join(" ");
    assert_eq!(
        args,
        "call --session --timeout 2 --dest io.github.melnaquib.handsfree.Highlight \
         --object-path /io/github/melnaquib/handsfree/Highlight \
         --method io.github.melnaquib.handsfree.Highlight.Show \
         int32 10 int32 -20 int32 300 int32 40"
    );
}

#[test]
fn hide_builds_the_gdbus_call_without_arguments() {
    let rec = Recorder::ok();
    GdbusHighlighter::new(&rec).hide().unwrap();
    let calls = rec.calls.lock().unwrap();
    let last = calls[0].1.last().unwrap();
    assert_eq!(last, "io.github.melnaquib.handsfree.Highlight.Hide");
}

#[test]
fn a_failed_call_is_unavailable() {
    let rec = Recorder::failing("name not owned");
    let err = GdbusHighlighter::new(&rec).hide().unwrap_err();
    assert_eq!(err, HighlightError::Unavailable("name not owned".into()));
}

#[test]
fn overlay_rejects_an_empty_rect_before_any_call() {
    let rec: &'static Recorder = Box::leak(Box::new(Recorder::ok()));
    let overlay = Overlay::new(Box::new(GdbusHighlighter::new(rec)));
    assert!(overlay.show(0, 0, 0, 10).is_err());
    assert!(rec.calls.lock().unwrap().is_empty());
}

#[test]
fn overlay_without_the_extension_does_not_fail_and_warns_once_per_episode() {
    let rec: &'static Recorder = Box::leak(Box::new(Recorder::failing("no such name")));
    let overlay = Overlay::new(Box::new(GdbusHighlighter::new(rec)));
    overlay.show(0, 0, 10, 10).unwrap();
    overlay.show(1, 1, 10, 10).unwrap();
    overlay.hide().unwrap();
    assert_eq!(overlay.warnings(), 1);

    // The extension appears: the episode ends. It vanishes again: a second warning.
    *rec.fail.lock().unwrap() = None;
    overlay.show(0, 0, 10, 10).unwrap();
    *rec.fail.lock().unwrap() = Some("gone".into());
    overlay.hide().unwrap();
    assert_eq!(overlay.warnings(), 2);
}

#[test]
fn detect_is_gdbus_on_gnome_and_unavailable_elsewhere() {
    let kde = Overlay::detect(Some("KDE"));
    kde.show(0, 0, 5, 5).unwrap();
    assert_eq!(kde.warnings(), 1);
    let other = Overlay::detect(None);
    other.show(0, 0, 5, 5).unwrap();
    assert_eq!(other.warnings(), 1);
    // Ubuntu reports "ubuntu:GNOME"; no call is made here, only the choice is checked.
    let gnome = Overlay::detect(Some("ubuntu:GNOME"));
    assert_eq!(gnome.warnings(), 0);
}

#[test]
fn the_extension_text_carries_the_contract() {
    for needle in [
        BUS_NAME,
        OBJECT_PATH,
        "name=\"Show\"",
        "name=\"Hide\"",
        "addTopChrome",
        "affectsInputRegion: false",
        "reactive: false",
        "wrapJSObject",
    ] {
        assert!(EXTENSION_JS.contains(needle), "extension.js lacks {needle}");
    }
    // Each Show argument is an int32 in the XML.
    assert_eq!(EXTENSION_JS.matches("type=\"i\"").count(), 4);
    assert!(EXTENSION_JS.contains(&format!("interface name=\"{INTERFACE}\"")));
}

#[test]
fn the_metadata_names_the_uuid_and_gnome_45_and_up() {
    assert!(METADATA_JSON.contains(&format!("\"uuid\": \"{EXTENSION_UUID}\"")));
    for v in ["45", "46", "47", "48"] {
        assert!(METADATA_JSON.contains(&format!("\"{v}\"")));
    }
}
