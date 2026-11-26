use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn dialog() -> SettingsDialog {
    let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
    SettingsDialog::new(&Settings::default(), path)
}

#[test]
fn the_brand_icon_decodes_to_rgba() {
    let (rgba, width, height) = icon_rgba().unwrap();
    assert_eq!((width, height), (64, 64));
    assert_eq!(rgba.len(), 64 * 64 * 4);
}

#[test]
fn the_settings_window_stays_until_cancel() {
    let mut app = SettingsApp(dialog());
    let mut closed = false;
    let mut harness = Harness::new_ui(|ui| closed |= app.draw(ui));
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    drop(harness);
    assert!(closed);
}
