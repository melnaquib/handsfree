//! The status window content: the run log, the last [`crate::log::LOG_CAPACITY`] lines of
//! handsfree's own log (time, level, message) with the run id on top. It shows what handsfree
//! reports about itself; it has no controls and adds no way to act on the desktop.

use crate::log::{lines_text, log_clear, log_snapshot, LogLevel, LogLine};
use eframe::egui;
use std::time::Duration;

/// While the window is shown it refreshes this often, so new lines appear without input.
const REFRESH: Duration = Duration::from_secs(1);

/// The line above the log: the run id of the newest line that has one.
pub(crate) fn header(lines: &[LogLine]) -> String {
    lines
        .iter()
        .rev()
        .find(|l| !l.run_id.is_empty())
        .map_or_else(
            || "No run id yet".to_string(),
            |l| format!("Run {}", l.run_id),
        )
}

/// Draw the status content into `ui`.
pub(crate) fn show(ui: &mut egui::Ui) {
    let lines = log_snapshot();
    ui.add_space(6.0);
    ui.label(egui::RichText::new("handsfree status").size(20.0).strong());
    ui.weak(header(&lines));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Copy").clicked() {
            ui.ctx().copy_text(lines_text(&lines));
        }
        if ui.button("Clear").clicked() {
            log_clear();
        }
    });
    ui.separator();
    egui::ScrollArea::vertical()
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if lines.is_empty() {
                ui.weak("Nothing has been logged yet.");
            }
            for line in &lines {
                let mut text = egui::RichText::new(line.text()).monospace();
                match line.level {
                    LogLevel::Warn => text = text.color(ui.visuals().warn_fg_color),
                    LogLevel::Error => text = text.color(ui.visuals().error_fg_color),
                    _ => {}
                }
                ui.label(text);
            }
        });
    ui.ctx().request_repaint_after(REFRESH);
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
