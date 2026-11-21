//! The real GUI launcher: runs the egui window on the calling thread.

use crate::app::HandsfreeApp;
use crate::gui::{GuiError, GuiLauncher, GuiOutcome};
use crate::settings::Settings;
use std::path::PathBuf;

/// Opens the handsfree window with eframe and blocks until it is closed.
/// Call it from the main thread, outside the async runtime.
#[derive(Debug, Clone)]
pub struct EguiGui {
    settings: Settings,
    settings_path: PathBuf,
}

impl EguiGui {
    /// A launcher whose Settings dialog edits `settings` and saves to `settings_path`.
    #[must_use]
    pub fn new(settings: Settings, settings_path: PathBuf) -> Self {
        Self {
            settings,
            settings_path,
        }
    }
}

impl GuiLauncher for EguiGui {
    fn start(&self) -> Result<GuiOutcome, GuiError> {
        let settings = self.settings.clone();
        let path = self.settings_path.clone();
        eframe::run_native(
            "handsfree",
            eframe::NativeOptions::default(),
            Box::new(move |_cc| Ok(Box::new(HandsfreeApp::new(settings, path)))),
        )
        .map_err(|e| GuiError(e.to_string()))?;
        Ok(GuiOutcome::Closed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opens a real window: needs a display, so it runs only on the remote
    /// test machine (`cargo test -- --ignored`).
    #[test]
    #[ignore = "needs a display; remote test machine only"]
    fn window_opens_and_closes() {
        // Interactive: close the window to finish.
        let gui = EguiGui::new(
            Settings::default(),
            std::env::temp_dir().join("hf-gui-test.toml"),
        );
        assert_eq!(gui.start().unwrap(), GuiOutcome::Closed);
    }
}
