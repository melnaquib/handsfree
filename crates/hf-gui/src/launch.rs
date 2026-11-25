//! Opens the window and runs it until it is closed.

use crate::app::App;
use crate::dialog::DialogHost;
use crate::systray;
use eframe::egui;
use hf_config::Settings;
use std::path::PathBuf;
use std::sync::mpsc::channel;

/// The window could not be opened or failed while running.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GuiError(pub String);

/// Open the handsfree window and block until it is closed. `dialogs` are shown in it.
///
/// # Errors
/// The window could not be created, for example there is no display.
pub fn run(
    settings: Settings,
    settings_path: PathBuf,
    dialogs: DialogHost,
) -> Result<(), GuiError> {
    eframe::run_native(
        "handsfree",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_visible(false),
            ..Default::default()
        },
        Box::new(move |cc| {
            let (tx, rx) = channel();
            let ctx = cc.egui_ctx.clone();
            let tray = systray::start(tx, move |action| {
                if action == systray::Action::Quit {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ctx.request_repaint();
            });
            let tray = tray
                .map_err(|err| tracing::warn!("{err}; the window has no menu"))
                .ok();
            Ok(Box::new(App::new(
                settings,
                settings_path,
                rx,
                dialogs,
                tray,
            )))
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
        let (_dialogs, host) = crate::dialog::channel();
        run(
            Settings::default(),
            std::env::temp_dir().join("hf-gui-test.toml"),
            host,
        )
        .unwrap();
    }
}
