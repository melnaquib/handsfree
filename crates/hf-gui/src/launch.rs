//! Opens the window and runs it until it is closed.

use crate::app::{HandsfreeApp, TrayView};
use crate::dialog::DialogHost;
use crate::tray::{tray_channel, TraySender};
use hf_config::Settings;
use std::path::PathBuf;

/// The window could not be opened or failed while running.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GuiError(pub String);

#[cfg(hf_tray)]
fn start_tray(sender: TraySender, ctx: &eframe::egui::Context) -> Option<Box<dyn TrayView>> {
    let ctx = ctx.clone();
    let wake = Box::new(move |action| {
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

#[cfg(not(hf_tray))]
fn start_tray(_sender: TraySender, _ctx: &eframe::egui::Context) -> Option<Box<dyn TrayView>> {
    None
}

/// Open the handsfree window and block until it is closed. `dialogs` are shown in it when given.
///
/// # Errors
/// The window could not be created, for example there is no display.
pub fn run(
    settings: Settings,
    settings_path: PathBuf,
    dialogs: Option<DialogHost>,
) -> Result<(), GuiError> {
    eframe::run_native(
        "handsfree",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            let (tray_tx, tray_rx) = tray_channel();
            let tray = start_tray(tray_tx, &cc.egui_ctx);
            let mut app = HandsfreeApp::new(settings, settings_path).with_tray(tray_rx, tray);
            if let Some(host) = dialogs {
                app = app.with_dialogs(host);
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| GuiError(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a display; remote test machine only"]
    fn window_opens_and_closes() {
        run(
            Settings::default(),
            std::env::temp_dir().join("hf-gui-test.toml"),
            None,
        )
        .unwrap();
    }
}
