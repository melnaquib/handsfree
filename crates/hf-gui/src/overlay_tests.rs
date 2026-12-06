use super::*;
use eframe::egui::WindowLevel;
use egui_kittest::Harness;

fn item(x: i32, y: i32, w: i32, h: i32, title: &str, descr: &str) -> OverlayItem {
    OverlayItem {
        x,
        y,
        w,
        h,
        title: title.to_string(),
        descr: descr.to_string(),
    }
}

fn style() -> HighlightStyle {
    hf_config::Highlight::default().style()
}

const SECOND: Duration = Duration::from_secs(1);

/// An overlay whose window "exists" (a context stands in for it).
fn running() -> Overlay {
    let overlay = Overlay::new();
    overlay.attach(egui::Context::default());
    overlay
}

#[test]
fn an_empty_list_too_many_items_and_an_empty_rectangle_are_refused() {
    assert!(validate_items(&[]).unwrap_err().contains("empty"));
    let many = vec![item(0, 0, 1, 1, "", ""); MAX_ITEMS + 1];
    assert!(validate_items(&many).unwrap_err().contains("too many"));
    assert!(validate_items(&many[..MAX_ITEMS]).is_ok());
    for bad in [item(0, 0, 0, 5, "", ""), item(0, 0, 5, -1, "", "")] {
        let err = validate_items(&[item(0, 0, 1, 1, "", ""), bad]).unwrap_err();
        assert!(err.contains("item 1") && err.contains("no area"), "{err}");
    }
    assert!(validate_items(&[item(-1920, -40, 10, 10, "", "")]).is_ok());
}

#[test]
fn text_is_cut_with_an_ellipsis_and_control_characters_become_spaces() {
    assert_eq!(clamp_text("short", 10), "short");
    assert_eq!(clamp_text("abcdef", 6), "abcdef");
    assert_eq!(clamp_text("abcdefg", 6), "abcde…");
    assert_eq!(clamp_text("a\nb\u{7}c\t", 10), "a b c ");
    assert_eq!(clamp_text("", 5), "");
    // Counts characters, not bytes.
    assert_eq!(clamp_text("ééééé", 3), "éé…");
}

#[test]
fn colours_are_converted_from_straight_rgba() {
    assert_eq!(to_color32([255, 0, 0, 255]), Color32::from_rgb(255, 0, 0));
    assert_eq!(to_color32([10, 20, 30, 0]), Color32::TRANSPARENT);
    assert_eq!(
        to_color32([255, 255, 255, 128]),
        Color32::from_rgba_unmultiplied(255, 255, 255, 128)
    );
}

#[test]
fn a_label_goes_above_unless_the_item_is_at_the_top_of_the_screen() {
    assert_eq!(placement(&item(10, 300, 5, 5, "t", "")), Placement::Above);
    assert_eq!(placement(&item(10, 20, 5, 5, "t", "")), Placement::Inside);
    assert_eq!(placement(&item(10, 0, 5, 5, "t", "")), Placement::Inside);
    // A monitor above the primary one has negative y: there is room above.
    assert_eq!(placement(&item(10, -500, 5, 5, "t", "")), Placement::Above);
}

#[test]
fn the_window_covers_the_items_and_the_room_for_their_labels() {
    assert_eq!(scene_bounds(&[]), None);
    let bare = scene_bounds(&[item(100, 300, 50, 40, "", "")]).unwrap();
    assert_eq!(
        bare,
        Rect::from_min_max(pos2(98.0, 298.0), pos2(152.0, 342.0))
    );
    let labelled = scene_bounds(&[item(100, 300, 50, 40, "t", "")]).unwrap();
    assert_eq!(labelled.min.y, 300.0 - LABEL_ROOM - PAD);
    assert_eq!(labelled.max, bare.max);
    // A label inside the item needs no room above.
    let top = scene_bounds(&[item(100, 10, 50, 40, "t", "d")]).unwrap();
    assert_eq!(top.min.y, 10.0 - PAD);
}

#[test]
fn the_window_is_the_union_of_all_items() {
    let b = scene_bounds(&[
        item(0, 400, 10, 10, "", ""),
        item(500, 700, 100, 50, "", ""),
    ])
    .unwrap();
    assert_eq!(b, Rect::from_min_max(pos2(-2.0, 398.0), pos2(602.0, 752.0)));
}

#[test]
fn label_rectangles_sit_above_or_inside() {
    let rect = Rect::from_min_size(pos2(50.0, 200.0), vec2(80.0, 40.0));
    let size = vec2(120.0, 30.0);
    let above = label_rect(rect, size, Placement::Above, 3.0);
    assert_eq!(above.min, pos2(50.0, 170.0));
    assert_eq!(above.size(), size);
    let inside = label_rect(rect, size, Placement::Inside, 3.0);
    assert_eq!(inside.min, pos2(53.0, 203.0));
}

#[test]
fn the_window_is_hidden_transparent_click_through_and_on_top() {
    let v = viewport_builder();
    assert_eq!(v.visible, Some(false));
    assert_eq!(v.decorations, Some(false));
    assert_eq!(v.transparent, Some(true));
    assert_eq!(v.window_level, Some(WindowLevel::AlwaysOnTop));
    assert_eq!(v.mouse_passthrough, Some(true));
    assert_eq!(v.taskbar, Some(false));
    assert_eq!(v.resizable, Some(false));
    assert_eq!(v.active, Some(false));
}

#[test]
fn the_clear_colour_is_fully_transparent() {
    let app = OverlayApp::new(&GLOBAL);
    let colour = eframe::App::clear_color(&app, &egui::Visuals::dark());
    assert_eq!(colour, [0.0; 4]);
}

#[test]
fn a_call_before_the_tray_started_the_overlay_is_an_error() {
    let overlay = Overlay::new();
    let err = overlay
        .show(&[item(0, 0, 5, 5, "", "")], &style(), SECOND)
        .unwrap_err();
    assert!(err.0.contains("not running"), "{err}");
    assert!(overlay.hide().unwrap_err().0.contains("tray"));
}

#[test]
fn a_failed_overlay_says_why_and_shows_nothing() {
    let overlay = running();
    overlay
        .show(&[item(0, 0, 5, 5, "", "")], &style(), SECOND)
        .unwrap();
    overlay.fail("the highlight overlay needs a display".to_string());
    let err = overlay
        .show(&[item(0, 0, 5, 5, "", "")], &style(), SECOND)
        .unwrap_err();
    assert!(err.0.contains("needs a display"), "{err}");
    assert!(overlay.current(Instant::now()).is_none());
}

#[test]
fn show_validates_before_it_stores_anything() {
    let overlay = running();
    assert!(overlay.show(&[], &style(), SECOND).is_err());
    assert!(overlay
        .show(&[item(0, 0, 0, 5, "", "")], &style(), SECOND)
        .is_err());
    assert!(overlay
        .show(&[item(0, 0, 5, 5, "", "")], &style(), Duration::ZERO)
        .is_err());
    assert!(overlay.current(Instant::now()).is_none());
}

#[test]
fn show_replaces_what_is_shown_cuts_text_and_hide_clears_all() {
    let overlay = running();
    let long = "x".repeat(MAX_DESCR_CHARS + 50);
    overlay
        .show(
            &[item(1, 2, 3, 4, "first", ""), item(5, 6, 7, 8, "", &long)],
            &style(),
            SECOND,
        )
        .unwrap();
    let first = overlay.current(Instant::now()).unwrap();
    assert_eq!(first.items.len(), 2);
    assert_eq!(first.items[0].title, "first");
    assert_eq!(first.items[1].descr.chars().count(), MAX_DESCR_CHARS);
    assert!(first.items[1].descr.ends_with('…'));

    overlay
        .show(&[item(9, 9, 9, 9, "second", "")], &style(), SECOND)
        .unwrap();
    let second = overlay.current(Instant::now()).unwrap();
    assert_eq!(second.items.len(), 1);
    assert_eq!(second.items[0].title, "second");
    assert!(second.generation > first.generation);

    overlay.hide().unwrap();
    assert!(overlay.current(Instant::now()).is_none());
    // Hiding when nothing is shown is not an error.
    overlay.hide().unwrap();
}

#[test]
fn a_scene_ends_at_its_deadline() {
    let overlay = running();
    overlay
        .show(
            &[item(0, 0, 5, 5, "", "")],
            &style(),
            Duration::from_secs(5),
        )
        .unwrap();
    let now = Instant::now();
    assert!(overlay.current(now).is_some());
    assert!(overlay.current(now + Duration::from_secs(4)).is_some());
    assert!(overlay.current(now + Duration::from_secs(6)).is_none());
    // It stays gone.
    assert!(overlay.current(now).is_none());
}

#[test]
fn a_call_while_the_window_is_starting_is_kept_for_its_first_frame() {
    let overlay = Overlay::new();
    overlay.begin();
    overlay
        .show(&[item(0, 0, 5, 5, "", "")], &style(), SECOND)
        .unwrap();
    assert!(overlay.current(Instant::now()).is_some());
}

#[test]
fn drawing_a_scene_with_labels_needs_no_display() {
    let overlay = running();
    overlay
        .show(
            &[
                item(40, 300, 120, 60, "Save", "the Save button"),
                item(10, 5, 80, 30, "Top item", ""),
                item(300, 300, 50, 50, "", ""),
            ],
            &style(),
            SECOND,
        )
        .unwrap();
    let scene = overlay.current(Instant::now()).unwrap();
    let bounds = scene_bounds(&scene.items).unwrap();
    let mut harness = Harness::new_ui(|ui| draw_scene(ui, &scene, bounds.min));
    harness.run();
}

#[test]
fn the_status_root_window_is_an_ordinary_visible_window() {
    let v = status_root_viewport();
    assert_eq!(v.title.as_deref(), Some("handsfree status"));
    // Not the overlay: decorated, opaque, takes input, in the taskbar.
    assert_eq!(v.transparent, None);
    assert_eq!(v.decorations, None);
    assert_eq!(v.mouse_passthrough, None);
    assert_eq!(v.taskbar, None);
    assert_eq!(v.visible, None);
    assert!(v.inner_size.is_some());
}

#[test]
fn the_status_root_minimizes_after_its_first_frame_and_a_close_request_only_minimizes() {
    assert_eq!(
        root_actions(1, false),
        RootActions {
            cancel_close: false,
            minimize: false
        }
    );
    assert!(root_actions(2, false).minimize);
    assert!(!root_actions(3, false).minimize);
    let closing = root_actions(7, true);
    assert!(closing.cancel_close && closing.minimize);
}

#[test]
fn the_status_root_clears_to_the_panel_colour_and_the_overlay_stays_transparent() {
    let mut app = OverlayApp::new(&GLOBAL);
    let visuals = egui::Visuals::dark();
    assert_eq!(eframe::App::clear_color(&app, &visuals), [0.0; 4]);
    app.root_status = true;
    assert_ne!(eframe::App::clear_color(&app, &visuals), [0.0; 4]);
}
