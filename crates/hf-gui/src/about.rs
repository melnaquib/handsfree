//! The About window content: brand file plus the version and licence from Cargo.

use eframe::egui;
use elegance::Button;
use hf_brand::BRAND;

/// The brand icon as a texture, made once and kept (a dropped handle frees the texture).
fn icon(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = egui::Id::NULL.with("about-icon");
    if let Some(texture) = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let (rgba, width, height) = crate::app::icon_rgba()?;
    let image = egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
    let texture = ctx.load_texture("about-icon", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

/// Draw the About content, centered; returns `true` when the user pressed Close.
pub fn show(ui: &mut egui::Ui) -> bool {
    let mut close = false;
    ui.vertical_centered(|ui| {
        ui.add_space(16.0);
        if let Some(icon) = icon(ui.ctx()) {
            ui.add(egui::Image::new(&icon).fit_to_exact_size(egui::vec2(72.0, 72.0)));
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new(&BRAND.app_name).size(26.0).strong());
        ui.weak(&BRAND.tagline);
        ui.add_space(12.0);
        ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
        ui.label(format!("License {}", env!("CARGO_PKG_LICENSE")));
        ui.add_space(4.0);
        ui.hyperlink(&BRAND.repository);
        ui.add_space(16.0);
        close = ui
            .add(Button::new("Close").outline().min_width(96.0))
            .clicked();
    });
    close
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
