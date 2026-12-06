use super::*;
use crate::doctor::{EXTENSION_JS, EXTENSION_UUID, METADATA_JSON};
use std::sync::Mutex;

/// Records every command and answers with a fixed result (the doctor tests use it too).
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

/// What a fake backend was asked.
#[derive(Debug, Clone, PartialEq)]
enum Call {
    Show(Vec<Item>, HighlightStyle, Duration),
    Hide,
}

/// A backend that records its calls and fails on demand.
#[derive(Default)]
struct Fake {
    calls: Mutex<Vec<Call>>,
    fail: Mutex<Option<String>>,
}

impl Fake {
    fn result(&self) -> Result<(), HighlightError> {
        match self.fail.lock().unwrap().clone() {
            Some(why) => Err(HighlightError::Unavailable(why)),
            None => Ok(()),
        }
    }
}

impl Highlighter for &'static Fake {
    fn show(
        &self,
        items: &[Item],
        style: &HighlightStyle,
        duration: Duration,
    ) -> Result<(), HighlightError> {
        self.calls
            .lock()
            .unwrap()
            .push(Call::Show(items.to_vec(), *style, duration));
        self.result()
    }

    fn hide(&self) -> Result<(), HighlightError> {
        self.calls.lock().unwrap().push(Call::Hide);
        self.result()
    }
}

fn fake() -> &'static Fake {
    Box::leak(Box::default())
}

fn style() -> HighlightStyle {
    hf_config::Highlight::default().style()
}

fn item(x: i32, y: i32, w: i32, h: i32) -> Item {
    Item::new(Rect::new(x, y, w, h).unwrap())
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
fn a_list_must_have_between_one_and_a_hundred_items() {
    assert_eq!(check_items(&[]), Err(HighlightError::NoItems));
    let many = vec![item(0, 0, 1, 1); MAX_ITEMS + 1];
    assert_eq!(
        check_items(&many),
        Err(HighlightError::TooManyItems { count: 101 })
    );
    assert_eq!(check_items(&many[..MAX_ITEMS]), Ok(()));
    assert_eq!(check_items(&many[..1]), Ok(()));
}

#[test]
fn text_is_cut_and_cleaned() {
    assert_eq!(clamp_text("short", 10), "short");
    assert_eq!(clamp_text("abcdefg", 6), "abcde…");
    assert_eq!(clamp_text("a\nb\u{7}c", 10), "a b c");
    assert_eq!(clamp_text("ééééé", 3), "éé…");
}

#[test]
fn items_go_on_the_wire_as_rect_title_descr_with_empty_for_none() {
    let items = [
        item(10, -20, 300, 40)
            .with_title("Save")
            .with_descr("the button"),
        item(1, 2, 3, 4).with_title("only a title"),
        item(5, 6, 7, 8),
        item(0, 0, 1, 1).with_descr(""),
    ];
    assert_eq!(
        to_wire(&items),
        vec![
            (
                (10, -20, 300, 40),
                "Save".to_string(),
                "the button".to_string()
            ),
            ((1, 2, 3, 4), "only a title".to_string(), String::new()),
            ((5, 6, 7, 8), String::new(), String::new()),
            ((0, 0, 1, 1), String::new(), String::new()),
        ]
    );
}

#[test]
fn the_wire_text_is_cut_at_its_limits() {
    let title = "t".repeat(MAX_TITLE_CHARS + 1);
    let descr = "d".repeat(MAX_DESCR_CHARS + 1);
    let wire = to_wire(&[item(0, 0, 1, 1).with_title(title).with_descr(descr)]);
    assert_eq!(wire[0].1.chars().count(), MAX_TITLE_CHARS);
    assert_eq!(wire[0].2.chars().count(), MAX_DESCR_CHARS);
    assert!(wire[0].1.ends_with('…') && wire[0].2.ends_with('…'));
}

#[test]
fn colours_are_written_as_css_rgba() {
    assert_eq!(css_rgba([255, 106, 19, 255]), "rgba(255, 106, 19, 1.000)");
    assert_eq!(css_rgba([0, 0, 0, 0]), "rgba(0, 0, 0, 0.000)");
    assert_eq!(css_rgba([1, 2, 3, 0x30]), "rgba(1, 2, 3, 0.188)");
}

#[test]
fn the_backend_is_gnome_on_gnome_egui_when_supported_and_none_otherwise() {
    for desktop in ["GNOME", "ubuntu:GNOME", "gnome"] {
        assert_eq!(choose_backend(Some(desktop), None), Backend::Gnome);
        // GNOME wins even where the egui overlay would work or not.
        assert_eq!(
            choose_backend(Some(desktop), Some(Err("wayland".into()))),
            Backend::Gnome
        );
    }
    assert_eq!(choose_backend(Some("KDE"), Some(Ok(()))), Backend::Egui);
    assert_eq!(choose_backend(None, Some(Ok(()))), Backend::Egui);
    assert_eq!(
        choose_backend(Some("KDE"), Some(Err("Wayland is unsupported".into()))),
        Backend::None("Wayland is unsupported".into())
    );
    assert!(matches!(
        choose_backend(Some("KDE"), None),
        Backend::None(_)
    ));
}

#[test]
fn the_default_duration_applies_and_a_given_duration_wins() {
    let backend = fake();
    let style = style();
    let overlay = Overlay::new(Box::new(backend), style);
    overlay.show(&[item(1, 2, 3, 4)], None).unwrap();
    overlay
        .show(&[item(1, 2, 3, 4)], Some(Duration::from_millis(250)))
        .unwrap();
    let calls = backend.calls.lock().unwrap();
    assert_eq!(
        calls[0],
        Call::Show(vec![item(1, 2, 3, 4)], style, Duration::from_secs(3))
    );
    assert_eq!(
        calls[1],
        Call::Show(vec![item(1, 2, 3, 4)], style, Duration::from_millis(250))
    );
}

#[test]
fn the_style_comes_from_the_settings() {
    let backend = fake();
    let settings = hf_config::Highlight {
        border_color: "#102030".into(),
        border_thickness: 7,
        default_duration_ms: 1500,
        ..Default::default()
    };
    let overlay = Overlay::new(Box::new(backend), settings.style());
    overlay.show(&[item(0, 0, 1, 1)], None).unwrap();
    match &backend.calls.lock().unwrap()[0] {
        Call::Show(_, style, duration) => {
            assert_eq!(style.border, [0x10, 0x20, 0x30, 0xFF]);
            assert_eq!(style.thickness, 7);
            assert_eq!(*duration, Duration::from_millis(1500));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn hide_is_forwarded_and_a_bad_list_sends_nothing() {
    let backend = fake();
    let overlay = Overlay::new(Box::new(backend), style());
    overlay.hide().unwrap();
    assert_eq!(*backend.calls.lock().unwrap(), vec![Call::Hide]);
    assert_eq!(overlay.show(&[], None), Err(HighlightError::NoItems));
    let many = vec![item(0, 0, 1, 1); MAX_ITEMS + 1];
    assert!(overlay.show(&many, None).is_err());
    assert_eq!(backend.calls.lock().unwrap().len(), 1);
}

#[test]
fn a_missing_overlay_does_not_fail_the_caller_and_warns_once_per_episode() {
    let backend = fake();
    *backend.fail.lock().unwrap() = Some("no such name".into());
    let overlay = Overlay::new(Box::new(backend), style());
    overlay.show(&[item(0, 0, 10, 10)], None).unwrap();
    overlay.show(&[item(1, 1, 10, 10)], None).unwrap();
    overlay.hide().unwrap();
    assert_eq!(overlay.warnings(), 1);

    // The overlay appears: the episode ends. It vanishes again: a second warning.
    *backend.fail.lock().unwrap() = None;
    overlay.show(&[item(0, 0, 10, 10)], None).unwrap();
    *backend.fail.lock().unwrap() = Some("gone".into());
    overlay.hide().unwrap();
    assert_eq!(overlay.warnings(), 2);
}

#[test]
fn try_show_returns_the_error_that_show_swallows() {
    let backend = fake();
    *backend.fail.lock().unwrap() = Some("no such name".into());
    let overlay = Overlay::new(Box::new(backend), style());
    assert_eq!(
        overlay.try_show(&[item(0, 0, 1, 1)], None),
        Err(HighlightError::Unavailable("no such name".into()))
    );
    assert_eq!(overlay.warnings(), 0);
}

#[test]
fn no_highlight_is_unavailable_for_its_reason() {
    let none = NoHighlight::new("not on this desktop");
    let err = none
        .show(&[item(0, 0, 1, 1)], &style(), Duration::from_secs(1))
        .unwrap_err();
    assert_eq!(
        err,
        HighlightError::Unavailable("not on this desktop".into())
    );
    assert!(none.hide().is_err());
}

#[test]
fn detect_on_an_unsupported_desktop_draws_nothing_and_warns_once() {
    // No display is needed: KDE without a tray overlay can only be unavailable here.
    let overlay = Overlay::detect(Some("KDE"), style());
    overlay.show(&[item(0, 0, 5, 5)], None).unwrap();
    overlay.show(&[item(0, 0, 5, 5)], None).unwrap();
    assert_eq!(overlay.warnings(), 1);
    let gnome = Overlay::detect(Some("ubuntu:GNOME"), style());
    // Choosing the GNOME backend makes no call.
    assert_eq!(gnome.warnings(), 0);
}

#[test]
fn the_extension_text_carries_the_contract() {
    for needle in [
        BUS_NAME,
        OBJECT_PATH,
        "name=\"Show\"",
        "name=\"SetStyle\"",
        "name=\"Hide\"",
        "addTopChrome",
        "affectsInputRegion: false",
        "reactive: false",
        "wrapJSObject",
    ] {
        assert!(EXTENSION_JS.contains(needle), "extension.js lacks {needle}");
    }
    assert!(EXTENSION_JS.contains(&format!("interface name=\"{INTERFACE}\"")));
}

/// The argument types of the method named `method` in the extension's interface XML, in order.
fn extension_arg_types(method: &str) -> Vec<String> {
    let start = EXTENSION_JS
        .find(&format!("<method name=\"{method}\""))
        .unwrap();
    let rest = &EXTENSION_JS[start..];
    let end = rest.find("</method>").or_else(|| rest.find("/>")).unwrap();
    rest[..end]
        .split("<arg type=\"")
        .skip(1)
        .map(|part| part.split('"').next().unwrap().to_string())
        .collect()
}

#[test]
fn the_extension_interface_matches_what_the_client_sends() {
    // Show takes the array of ((x, y, w, h), title, descr) that `to_wire` builds.
    assert_eq!(extension_arg_types("Show"), ["a((iiii)ss)"]);
    // SetStyle takes border, fill, thickness, text colour, background (ssiss).
    assert_eq!(extension_arg_types("SetStyle"), ["s", "s", "i", "s", "s"]);
    assert!(extension_arg_types("Hide").is_empty());
}

#[test]
fn the_extension_only_accepts_styles_in_the_shape_the_client_writes() {
    // The colour check in the extension is a regular expression; the client writes this shape.
    assert!(EXTENSION_JS.contains("const COLOUR = /^rgba\\("));
    assert_eq!(css_rgba([255, 106, 19, 255]), "rgba(255, 106, 19, 1.000)");
    // The extension's text limits are the client's.
    assert!(EXTENSION_JS.contains(&format!("const MAX_ITEMS = {MAX_ITEMS};")));
    assert!(EXTENSION_JS.contains(&format!("const MAX_TITLE = {MAX_TITLE_CHARS};")));
    assert!(EXTENSION_JS.contains(&format!("const MAX_DESCR = {MAX_DESCR_CHARS};")));
}

#[test]
fn the_metadata_names_the_uuid_and_gnome_45_and_up() {
    assert!(METADATA_JSON.contains(&format!("\"uuid\": \"{EXTENSION_UUID}\"")));
    for v in ["45", "46", "47", "48", "49", "50"] {
        assert!(METADATA_JSON.contains(&format!("\"{v}\"")));
    }
}
