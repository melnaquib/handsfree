use super::*;
use eframe::egui::{pos2, vec2, Rect, WindowLevel};

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| (*v).to_string())
    }
}

const SECOND: Duration = Duration::from_secs(1);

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

#[test]
fn a_valid_rectangle_passes_including_negative_positions() {
    assert!(check(100.0, 200.0, 300.0, 150.0, SECOND).is_ok());
    assert!(check(-1920.0, -50.0, 10.0, 10.0, SECOND).is_ok());
}

#[test]
fn bad_sizes_are_refused() {
    for (w, h) in [
        (0.0, 10.0),
        (10.0, 0.0),
        (-5.0, 10.0),
        (10.0, -5.0),
        (f32::NAN, 10.0),
        (10.0, f32::INFINITY),
    ] {
        assert!(check(0.0, 0.0, w, h, SECOND).is_err(), "{w} x {h}");
    }
}

#[test]
fn bad_positions_and_durations_are_refused() {
    assert!(check(f32::NAN, 0.0, 10.0, 10.0, SECOND).is_err());
    assert!(check(0.0, f32::NEG_INFINITY, 10.0, 10.0, SECOND).is_err());
    assert!(check(0.0, 0.0, 10.0, 10.0, Duration::ZERO).is_err());
}

#[test]
fn the_viewport_is_a_click_through_transparent_window_on_top_at_the_rectangle() {
    let v = viewport_builder(100.0, 200.0, 300.0, 150.0);
    assert_eq!(v.position, Some(pos2(100.0, 200.0)));
    assert_eq!(v.inner_size, Some(vec2(300.0, 150.0)));
    assert_eq!(v.decorations, Some(false));
    assert_eq!(v.transparent, Some(true));
    assert_eq!(v.window_level, Some(WindowLevel::AlwaysOnTop));
    assert_eq!(v.mouse_passthrough, Some(true));
    assert_eq!(v.taskbar, Some(false));
    assert_eq!(v.resizable, Some(false));
    assert_eq!(v.active, Some(false));
}

#[test]
fn the_border_stays_inside_the_window() {
    let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 150.0));
    let border = border_rect(window);
    assert!(window.contains_rect(border.expand(STROKE_WIDTH / 2.0)));
    assert_eq!(border.width(), 300.0 - STROKE_WIDTH);
}

#[test]
fn the_clear_colour_is_fully_transparent() {
    let app = HighlightApp {
        deadline: Instant::now(),
    };
    let colour = eframe::App::clear_color(&app, &egui::Visuals::dark());
    assert_eq!(colour, [0.0; 4]);
}

#[test]
fn an_unsupported_or_invalid_request_makes_no_window() {
    // On a machine without a display or on Wayland the support check fails first; with a display
    // the invalid size fails. Either way an error comes back at once and nothing is opened.
    assert!(highlight_window(0.0, 0.0, -1.0, 10.0, SECOND).is_err());
}
