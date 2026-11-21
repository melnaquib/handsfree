//! The real GUI launcher: runs the egui window on the calling thread.

use crate::app::HandsfreeApp;
use crate::gui::{GuiError, GuiLauncher, GuiOutcome};

/// Opens the handsfree window with eframe and blocks until it is closed.
/// Call it from the main thread, outside the async runtime.
#[derive(Debug, Default, Clone, Copy)]
pub struct EguiGui;

impl GuiLauncher for EguiGui {
    fn start(&self) -> Result<GuiOutcome, GuiError> {
        eframe::run_native(
            "handsfree",
            eframe::NativeOptions::default(),
            Box::new(|_cc| Ok(Box::new(HandsfreeApp))),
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
        assert_eq!(EguiGui.start().unwrap(), GuiOutcome::Closed);
    }
}
