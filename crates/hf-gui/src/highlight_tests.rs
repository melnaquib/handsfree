use super::*;

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| (*v).to_string())
    }
}

#[test]
fn windows_and_macos_are_supported_without_looking_at_the_environment() {
    assert!(session_support(false, env(&[])).is_ok());
    assert!(session_support(false, env(&[("XDG_SESSION_TYPE", "wayland")])).is_ok());
}

#[test]
fn x11_is_supported() {
    let x11 = [("XDG_SESSION_TYPE", "x11"), ("DISPLAY", ":0")];
    assert!(session_support(true, env(&x11)).is_ok());
    assert!(session_support(true, env(&[("DISPLAY", ":1")])).is_ok());
}

#[test]
fn wayland_is_unsupported_by_session_type_even_with_xwayland() {
    let wayland = [("XDG_SESSION_TYPE", "wayland"), ("DISPLAY", ":0")];
    let err = session_support(true, env(&wayland)).unwrap_err();
    assert!(err.contains("Wayland"), "{err}");
}

#[test]
fn wayland_is_unsupported_by_wayland_display() {
    let wayland = [("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0")];
    assert!(session_support(true, env(&wayland))
        .unwrap_err()
        .contains("Wayland"));
    assert!(session_support(true, env(&[("XDG_SESSION_TYPE", "Wayland")])).is_err());
}

#[test]
fn an_empty_wayland_display_does_not_make_a_session_wayland() {
    let x11 = [("WAYLAND_DISPLAY", ""), ("DISPLAY", ":0")];
    assert!(session_support(true, env(&x11)).is_ok());
}

#[test]
fn linux_without_any_display_is_an_error() {
    let err = session_support(true, env(&[])).unwrap_err();
    assert!(err.contains("needs a display"), "{err}");
    assert!(session_support(true, env(&[("DISPLAY", "")])).is_err());
}
