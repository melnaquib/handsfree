//! The real GUI launcher: runs the egui window on the calling thread.

use crate::app::{HandsfreeApp, TrayView};
use crate::approval::ApprovalInbox;
use crate::gui::{GuiError, GuiLauncher, GuiOutcome};
use crate::settings::Settings;
use crate::tray::{tray_channel, TraySender};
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

/// Starts the system tray when handsfree was built with `--cfg hf_tray`. A tray that cannot start
/// is logged once and the window runs without it.
#[cfg(hf_tray)]
fn start_tray(sender: TraySender, ctx: &eframe::egui::Context) -> Option<Box<dyn TrayView>> {
    let ctx = ctx.clone();
    let wake = Box::new(move |action| {
        // A Quit closes the window directly: a minimised window may draw no frame to see it.
        if action == crate::menu::MenuAction::Quit {
            ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    });
    match crate::tray_backend::start(sender, crate::run_control::RunState::Idle, wake) {
        Ok(handle) => Some(Box::new(handle)),
        Err(err) => {
            tracing::warn!("the system tray did not start: {err}");
            None
        }
    }
}

/// Without `--cfg hf_tray` there is no tray.
#[cfg(not(hf_tray))]
fn start_tray(_sender: TraySender, _ctx: &eframe::egui::Context) -> Option<Box<dyn TrayView>> {
    None
}

impl GuiLauncher for EguiGui {
    fn start(&self) -> Result<GuiOutcome, GuiError> {
        let settings = self.settings.clone();
        let path = self.settings_path.clone();
        let inbox = self.approvals.lock().ok().and_then(|mut g| g.take());
        eframe::run_native(
            "handsfree",
            eframe::NativeOptions::default(),
            Box::new(move |cc| {
                let (tray_tx, tray_rx) = tray_channel();
                let tray = start_tray(tray_tx, &cc.egui_ctx);
                let mut app = HandsfreeApp::new(settings, path).with_tray(tray_rx, tray);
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
