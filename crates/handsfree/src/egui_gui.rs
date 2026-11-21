//! The real GUI launcher: runs the egui window on the calling thread.

use crate::app::HandsfreeApp;
use crate::approval::ApprovalInbox;
use crate::gui::{GuiError, GuiLauncher, GuiOutcome};
use crate::settings::Settings;
use std::path::PathBuf;
use std::sync::Mutex;

/// Opens the handsfree window with eframe and blocks until it is closed.
/// Call it from the main thread, outside the async runtime.
#[derive(Debug)]
pub struct EguiGui {
    settings: Settings,
    settings_path: PathBuf,
    approvals: Mutex<Option<ApprovalInbox>>,
}

impl EguiGui {
    /// A launcher whose Settings dialog edits `settings` and saves to `settings_path`.
    #[must_use]
    pub fn new(settings: Settings, settings_path: PathBuf) -> Self {
        Self {
            settings,
            settings_path,
            approvals: Mutex::new(None),
        }
    }

    /// Show approval requests from `inbox` in the window. Only the GUI can
    /// answer them.
    #[must_use]
    pub fn with_approvals(self, inbox: ApprovalInbox) -> Self {
        Self {
            approvals: Mutex::new(Some(inbox)),
            ..self
        }
    }
}

impl GuiLauncher for EguiGui {
    fn start(&self) -> Result<GuiOutcome, GuiError> {
        let settings = self.settings.clone();
        let path = self.settings_path.clone();
        let inbox = self.approvals.lock().ok().and_then(|mut g| g.take());
        eframe::run_native(
            "handsfree",
            eframe::NativeOptions::default(),
            Box::new(move |_cc| {
                let mut app = HandsfreeApp::new(settings, path);
                if let Some(inbox) = inbox {
                    app = app.with_inbox(inbox);
                }
                Ok(Box::new(app))
            }),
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
