//! The About window: name, version, licence and project link, all from the
//! build's package data so they cannot drift. Read-only.

use eframe::egui;

/// What About shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutInfo {
    /// Program name.
    pub name: &'static str,
    /// Version.
    pub version: &'static str,
    /// Licence identifier.
    pub license: &'static str,
    /// Project link, shown as text.
    pub repository: &'static str,
}

impl AboutInfo {
    /// The running build's information.
    #[must_use]
    pub fn current() -> Self {
        Self {
            // The product, not this crate: `hf-gui` shares the workspace version and licence.
            name: "handsfree",
            version: env!("CARGO_PKG_VERSION"),
            license: env!("CARGO_PKG_LICENSE"),
            repository: env!("CARGO_PKG_REPOSITORY"),
        }
    }
}

/// Draw the About content; returns `true` when the user pressed Close.
pub fn show(ui: &mut egui::Ui, info: &AboutInfo) -> bool {
    ui.heading(info.name);
    ui.label(format!("Version {}", info.version));
    ui.label(format!("License {}", info.license));
    ui.label(info.repository);
    ui.button("Close").clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    #[test]
    fn info_comes_from_the_build() {
        let i = AboutInfo::current();
        assert_eq!(i.name, "handsfree");
        assert!(!i.version.is_empty());
        assert_eq!(i.license, "Apache-2.0");
        assert!(i.repository.starts_with("https://"));
    }

    #[test]
    fn window_shows_name_version_license_and_link() {
        let info = AboutInfo::current();
        let harness = Harness::new_ui(|ui| {
            show(ui, &info);
        });
        let _ = harness.get_by_label("handsfree");
        let _ = harness.get_by_label(&format!("Version {}", info.version));
        let _ = harness.get_by_label("License Apache-2.0");
        let _ = harness.get_by_label(info.repository);
        let _ = harness.get_by_label("Close");
    }
}
