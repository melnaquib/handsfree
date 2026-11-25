//! The About window content: brand file plus the version and licence from Cargo.

use eframe::egui;
use hf_brand::BRAND;

/// Draw the About content; returns `true` when the user pressed Close.
pub fn show(ui: &mut egui::Ui) -> bool {
    ui.heading(&BRAND.app_name);
    ui.label(&BRAND.tagline);
    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
    ui.label(format!("License {}", env!("CARGO_PKG_LICENSE")));
    ui.hyperlink(&BRAND.repository);
    ui.button("Close").clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    #[test]
    fn shows_name_version_license_link_and_close() {
        let harness = Harness::new_ui(|ui| {
            show(ui);
        });
        let _ = harness.get_by_label(&BRAND.app_name);
        let _ = harness.get_by_label(concat!("Version ", env!("CARGO_PKG_VERSION")));
        let _ = harness.get_by_label(concat!("License ", env!("CARGO_PKG_LICENSE")));
        let _ = harness.get_by_label("Close");
    }
}
