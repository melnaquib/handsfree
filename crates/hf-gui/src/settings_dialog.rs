//! The Settings dialog: edits the [`Settings`] of hf-coy.2 and saves them.
//! It only edits the settings file; it adds no way to act on the desktop.

use eframe::egui;
use hf_config::{PermissionExpiry, Settings, SettingsError};
use std::path::PathBuf;

/// What the dialog wants the app to do after a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogEvent {
    /// Keep the dialog open.
    None,
    /// Settings were validated and written; close the dialog.
    Saved,
    /// Close without saving.
    Cancelled,
}

/// Edit state for the dialog.
#[derive(Debug)]
pub struct SettingsDialog {
    /// What is on disk: Reset goes back to it.
    saved: Settings,
    draft: Settings,
    logs_folder: String,
    shots_folder: String,
    path: PathBuf,
    error: Option<String>,
}

fn expiry_text(e: PermissionExpiry) -> &'static str {
    match e {
        PermissionExpiry::Never => "never",
        PermissionExpiry::EachSession => "each session",
        PermissionExpiry::Instantly => "instantly",
        PermissionExpiry::AfterTime => "after time",
    }
}

impl SettingsDialog {
    /// Start editing a copy of `current`; Save writes to `path`.
    #[must_use]
    pub fn new(current: &Settings, path: PathBuf) -> Self {
        Self {
            saved: current.clone(),
            logs_folder: current.logs.folder.to_string_lossy().into_owned(),
            shots_folder: current.screenshots.folder.to_string_lossy().into_owned(),
            draft: current.clone(),
            path,
            error: None,
        }
    }

    /// The last error shown to the user.
    #[cfg(test)]
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Throw away the edits and show what is saved.
    pub fn reset(&mut self) {
        *self = Self::new(&self.saved.clone(), self.path.clone());
    }

    /// Validate and write the draft. On failure nothing is written and the
    /// error is kept for display (it never echoes a rejected key).
    ///
    /// # Errors
    /// The [`SettingsError`] from validation or writing.
    pub fn try_save(&mut self) -> Result<(), SettingsError> {
        let mut s = self.draft.clone();
        s.logs.folder = PathBuf::from(&self.logs_folder);
        s.screenshots.folder = PathBuf::from(&self.shots_folder);
        match s.save_to(&self.path) {
            Ok(()) => {
                self.error = None;
                self.saved = s;
                Ok(())
            }
            Err(e) => {
                self.error = Some(e.to_string());
                Err(e)
            }
        }
    }

    /// Draw the dialog; returns what the app should do.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> DialogEvent {
        let mut event = DialogEvent::None;
        egui::ScrollArea::vertical()
            .max_height(480.0)
            .show(ui, |ui| {
                let d = &mut self.draft;
                ui.heading("MCP");
                ui.checkbox(&mut d.mcp.stdio, "Serve MCP over stdio");
                ui.checkbox(&mut d.mcp.http.enabled, "Serve MCP over HTTP");
                ui.horizontal(|ui| {
                    let l = ui.label("HTTP port (loopback only)");
                    ui.add(egui::DragValue::new(&mut d.mcp.http.port).range(0..=65535))
                        .labelled_by(l.id);
                });
                ui.heading("Logs");
                ui.horizontal(|ui| {
                    let l = ui.label("Log folder");
                    ui.text_edit_singleline(&mut self.logs_folder)
                        .labelled_by(l.id);
                });
                ui.heading("Screenshots");
                ui.checkbox(&mut d.screenshots.enabled, "Screenshots enabled");
                ui.horizontal(|ui| {
                    let l = ui.label("Screenshot folder");
                    ui.text_edit_singleline(&mut self.shots_folder)
                        .labelled_by(l.id);
                });
                ui.horizontal(|ui| {
                    let l = ui.label("Screenshot interval (s)");
                    ui.add(egui::DragValue::new(&mut d.screenshots.interval_secs))
                        .labelled_by(l.id);
                });
                ui.heading("Permissions");
                egui::ComboBox::from_label("Permissions expire")
                    .selected_text(expiry_text(d.permissions.expire))
                    .show_ui(ui, |ui| {
                        for e in [
                            PermissionExpiry::Never,
                            PermissionExpiry::EachSession,
                            PermissionExpiry::Instantly,
                            PermissionExpiry::AfterTime,
                        ] {
                            ui.selectable_value(&mut d.permissions.expire, e, expiry_text(e));
                        }
                    });
                ui.horizontal(|ui| {
                    let l = ui.label("Expire after (s)");
                    ui.add(egui::DragValue::new(&mut d.permissions.expire_after))
                        .labelled_by(l.id);
                });
                ui.heading("Run");
                ui.checkbox(
                    &mut d.run.remember_permissions_across_sessions,
                    "Remember permissions across sessions",
                );
                ui.checkbox(&mut d.run.pause_on_user_activity, "Pause on user activity");
                ui.horizontal(|ui| {
                    let l = ui.label("Default op delay (ms)");
                    ui.add(egui::DragValue::new(&mut d.run.default_op_delay_ms))
                        .labelled_by(l.id);
                });
                ui.heading("LLM");
                ui.checkbox(&mut d.llm.enabled, "LLM enabled");
                text_row(ui, "LLM endpoint", &mut d.llm.endpoint);
                text_row(ui, "LLM model", &mut d.llm.model);
                text_row(ui, "LLM API key variable name", &mut d.llm.api_key_env);
                ui.heading("jev");
                ui.checkbox(&mut d.jev.enabled, "jev enabled");
                text_row(ui, "jev endpoint", &mut d.jev.endpoint);
                text_row(ui, "jev model", &mut d.jev.model);
                text_row(ui, "jev API key variable name", &mut d.jev.api_key_env);
                ui.weak("API key fields take the NAME of an environment variable, never the key.");
                ui.heading("GUI");
                ui.checkbox(&mut d.gui.enabled, "Start the GUI");
            });
        ui.separator();
        ui.weak("Changes apply the next time handsfree starts.");
        if let Some(err) = &self.error {
            ui.colored_label(egui::Color32::RED, err);
        }
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() && self.try_save().is_ok() {
                event = DialogEvent::Saved;
            }
            if ui.button("Apply").clicked() {
                let _ = self.try_save();
            }
            if ui.button("Reset").clicked() {
                self.reset();
            }
            if ui.button("Cancel").clicked() {
                event = DialogEvent::Cancelled;
            }
        });
        event
    }
}

fn text_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        let l = ui.label(label);
        ui.text_edit_singleline(value).labelled_by(l.id);
    });
}

#[cfg(test)]
#[path = "settings_dialog_tests.rs"]
mod tests;
