#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[test]
fn names_characters_and_function_keys_are_keys() {
    assert_eq!(parse_key("Enter").unwrap(), (Key::Enter, vec![]));
    assert_eq!(parse_key("esc").unwrap(), (Key::Escape, vec![]));
    assert_eq!(parse_key("a").unwrap(), (Key::Char('a'), vec![]));
    assert_eq!(parse_key("7").unwrap(), (Key::Char('7'), vec![]));
    assert_eq!(parse_key("F5").unwrap(), (Key::F(5), vec![]));
    assert_eq!(parse_key("pagedown").unwrap(), (Key::PageDown, vec![]));
    assert_eq!(parse_key("plus").unwrap(), (Key::Char('+'), vec![]));
}

#[test]
fn modifiers_come_before_the_key() {
    assert_eq!(
        parse_key("ctrl+l").unwrap(),
        (Key::Char('l'), vec![Key::Ctrl])
    );
    assert_eq!(
        parse_key("Ctrl + Shift + Tab").unwrap(),
        (Key::Tab, vec![Key::Ctrl, Key::Shift])
    );
    assert_eq!(
        parse_key("alt+left").unwrap(),
        (Key::ArrowLeft, vec![Key::Alt])
    );
    assert_eq!(
        parse_key("super+d").unwrap(),
        (Key::Char('d'), vec![Key::Meta])
    );
    assert_eq!(parse_key("shift").unwrap(), (Key::Shift, vec![]));
}

#[test]
fn bad_presses_are_refused_with_a_reason() {
    for text in [
        "",
        "+",
        "ctrl+",
        "ctrl+ctrl+l",
        "enter+l",
        "f0",
        "f25",
        "banana",
        "ctrl+banana",
    ] {
        let err = parse_key(text).unwrap_err();
        assert!(
            matches!(err, StepError::BadArgs(m) if m.contains("not a key press")),
            "{text}"
        );
    }
}
