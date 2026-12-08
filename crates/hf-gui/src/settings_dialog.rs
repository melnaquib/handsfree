//! The Settings dialog: edits the [`Settings`] of hf-coy.2 and saves them.
//! It only edits the settings file; it adds no way to act on the desktop.

use eframe::egui;
use elegance::{Accent, Button, Callout, CalloutTone, Card, Select, Switch, TabBar, TextInput};
use hf_config::{
    Highlight, PermissionExpiry, SequenceApproval, Settings, SettingsError, MAX_BORDER_THICKNESS,
    MAX_HIGHLIGHT_DURATION_MS,
};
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
    /// The selected tab.
    tab: usize,
    logs_folder: String,
    shots_folder: String,
    path: PathBuf,
    error: Option<String>,
}

const TABS: [&str; 4] = ["General", "Files", "Safety", "Integrations"];

const EXPIRY: [PermissionExpiry; 4] = [
    PermissionExpiry::Never,
    PermissionExpiry::EachSession,
    PermissionExpiry::Instantly,
    PermissionExpiry::AfterTime,
];

fn expiry_text(e: PermissionExpiry) -> &'static str {
    match e {
        PermissionExpiry::Never => "never",
        PermissionExpiry::EachSession => "each session",
        PermissionExpiry::Instantly => "instantly",
        PermissionExpiry::AfterTime => "after time",
    }
}

const SEQUENCE_APPROVAL: [(SequenceApproval, &str); 4] = [
    (SequenceApproval::None, "none"),
    (SequenceApproval::AtStart, "at start"),
    (SequenceApproval::PerStepAct, "each act step"),
    (SequenceApproval::PerStep, "each step"),
];

impl SettingsDialog {
    /// Start editing a copy of `current`; Save writes to `path`.
    #[must_use]
    pub fn new(current: &Settings, path: PathBuf) -> Self {
        Self {
            saved: current.clone(),
            tab: 0,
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

    /// Draw the dialog: tabs of cards in the middle, the buttons in a bar at the bottom.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> DialogEvent {
        let mut event = DialogEvent::None;
        egui::Panel::bottom("buttons").show(ui, |ui| {
            ui.add_space(8.0);
            if let Some(err) = &self.error {
                Callout::new(CalloutTone::Danger)
                    .body(err.as_str())
                    .tinted()
                    .show(ui, |_| {});
            }
            ui.weak("Changes apply the next time handsfree starts.");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(Button::new("Save").accent(Accent::Blue)).clicked()
                        && self.try_save().is_ok()
                    {
                        event = DialogEvent::Saved;
                    }
                    if ui.add(Button::new("Apply").outline()).clicked() {
                        let _ = self.try_save();
                    }
                    if ui.add(Button::new("Reset").outline()).clicked() {
                        self.reset();
                    }
                    if ui.add(Button::new("Cancel").outline()).clicked() {
                        event = DialogEvent::Cancelled;
                    }
                });
            });
            ui.add_space(8.0);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add(TabBar::new(&mut self.tab, TABS));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().show(ui, |ui| self.tab_page(ui));
        });
        event
    }

    /// The cards of the selected tab.
    fn tab_page(&mut self, ui: &mut egui::Ui) {
        let d = &mut self.draft;
        match self.tab {
            0 => {
                card(ui, "MCP", |ui| {
                    row(ui, "Serve MCP over stdio", |ui| {
                        toggle(ui, &mut d.mcp.stdio)
                    });
                    row(ui, "Serve MCP over HTTP", |ui| {
                        toggle(ui, &mut d.mcp.http.enabled)
                    });
                    row(ui, "HTTP port (loopback only)", |ui| {
                        ui.add(egui::DragValue::new(&mut d.mcp.http.port).range(0..=65535))
                    });
                    row(ui, "Say every tool is read-only (experiment)", |ui| {
                        toggle(ui, &mut d.mcp.force_read_only_hints)
                    });
                });
                card(ui, "GUI", |ui| {
                    row(ui, "Start the GUI", |ui| toggle(ui, &mut d.gui.enabled));
                });
                card(ui, "Highlight", |ui| highlight_card(ui, &mut d.highlight));
            }
            1 => {
                card(ui, "Logs", |ui| {
                    text(ui, "Log folder", &mut self.logs_folder);
                });
                card(ui, "Screenshots", |ui| {
                    row(ui, "Screenshots enabled", |ui| {
                        toggle(ui, &mut d.screenshots.enabled)
                    });
                    text(ui, "Screenshot folder", &mut self.shots_folder);
                    row(ui, "Screenshot interval (s)", |ui| {
                        ui.add(egui::DragValue::new(&mut d.screenshots.interval_secs))
                    });
                });
            }
            2 => {
                card(ui, "Permissions", |ui| {
                    ui.add(
                        Select::new("expire", &mut d.permissions.expire)
                            .label("Permissions expire")
                            .width(200.0)
                            .options(EXPIRY.map(|e| (e, expiry_text(e)))),
                    );
                    row(ui, "Expire after (s)", |ui| {
                        ui.add(egui::DragValue::new(&mut d.permissions.expire_after))
                    });
                });
                card(ui, "Run", |ui| {
                    row(ui, "Remember permissions across sessions", |ui| {
                        toggle(ui, &mut d.run.remember_permissions_across_sessions)
                    });
                    row(ui, "Pause on user activity", |ui| {
                        toggle(ui, &mut d.run.pause_on_user_activity)
                    });
                    row(ui, "Default step delay (ms)", |ui| {
                        ui.add(egui::DragValue::new(&mut d.run.default_step_delay_ms))
                    });
                    optional_ms(
                        ui,
                        "Pre step delay (ms), beats the plan's",
                        &mut d.run.pre_step_delay_ms,
                    );
                    optional_ms(
                        ui,
                        "Post step delay (ms), beats the plan's",
                        &mut d.run.post_step_delay_ms,
                    );
                    row(ui, "Plan max time (s)", |ui| {
                        ui.add(
                            egui::DragValue::new(&mut d.run.plan_max_time_secs).range(1..=86_400),
                        )
                    });
                    row(ui, "Approval timeout (s)", |ui| {
                        ui.add(
                            egui::DragValue::new(&mut d.run.approval_timeout_secs)
                                .range(1..=86_400),
                        )
                    });
                    ui.add(
                        Select::new("sequence_approval", &mut d.run.sequence_approval)
                            .label("Sequence approval")
                            .width(200.0)
                            .options(SEQUENCE_APPROVAL),
                    );
                });
            }
            _ => {
                card(ui, "LLM", |ui| {
                    row(ui, "LLM enabled", |ui| toggle(ui, &mut d.llm.enabled));
                    text(ui, "LLM endpoint", &mut d.llm.endpoint);
                    text(ui, "LLM model", &mut d.llm.model);
                    text(ui, "LLM API key variable name", &mut d.llm.api_key_env);
                });
                card(ui, "jev", |ui| {
                    row(ui, "jev enabled", |ui| toggle(ui, &mut d.jev.enabled));
                    text(ui, "jev endpoint", &mut d.jev.endpoint);
                    text(ui, "jev model", &mut d.jev.model);
                    text(ui, "jev API key variable name", &mut d.jev.api_key_env);
                });
                ui.weak("API key fields take the NAME of an environment variable, never the key.");
            }
        }
    }
}

/// The rows of the Highlight card. An empty colour is the brand default, shown as the hint.
fn highlight_card(ui: &mut egui::Ui, h: &mut Highlight) {
    let brand = hf_brand::highlight_defaults();
    color_text(
        ui,
        "Highlight border colour",
        &mut h.border_color,
        brand.border,
    );
    color_text(ui, "Highlight fill colour", &mut h.fill_color, brand.fill);
    color_text(
        ui,
        "Highlight label text colour",
        &mut h.label_text_color,
        brand.label_text,
    );
    color_text(
        ui,
        "Highlight label background colour",
        &mut h.label_background_color,
        brand.label_background,
    );
    row(ui, "Highlight border thickness (px)", |ui| {
        ui.add(egui::DragValue::new(&mut h.border_thickness).range(1..=MAX_BORDER_THICKNESS))
    });
    row(ui, "Highlight default duration (ms)", |ui| {
        ui.add(
            egui::DragValue::new(&mut h.default_duration_ms).range(1..=MAX_HIGHLIGHT_DURATION_MS),
        )
    });
}

/// A colour field (`#RRGGBB` or `#RRGGBBAA`); empty means `default`, which is shown as the hint.
fn color_text(ui: &mut egui::Ui, label: &str, value: &mut String, default: [u8; 4]) {
    let hint = format!(
        "#{:02X}{:02X}{:02X}{:02X} (brand default)",
        default[0], default[1], default[2], default[3]
    );
    ui.add(
        TextInput::new(value)
            .label(label)
            .hint(&hint)
            .desired_width(f32::INFINITY),
    );
}

/// A titled group of rows.
fn card(ui: &mut egui::Ui, title: &str, rows: impl FnOnce(&mut egui::Ui)) {
    Card::new().heading(title).show(ui, rows);
    ui.add_space(8.0);
}

/// A label on the left and its control on the right; the label also names the control.
fn row(ui: &mut egui::Ui, label: &str, control: impl FnOnce(&mut egui::Ui) -> egui::Response) {
    ui.horizontal(|ui| {
        let name = ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            control(ui).labelled_by(name.id);
        });
    });
}

/// A setting that may be unset: a switch that sets it, and its value when set.
fn optional_ms(ui: &mut egui::Ui, label: &str, value: &mut Option<u64>) {
    row(ui, label, |ui| {
        let mut set = value.is_some();
        let switch = toggle(ui, &mut set);
        match (set, value.is_some()) {
            (true, false) => *value = Some(0),
            (false, true) => *value = None,
            _ => {}
        }
        if let Some(ms) = value {
            ui.add(egui::DragValue::new(ms));
        }
        switch
    });
}

fn toggle(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    ui.add(Switch::new(value, "").hide_label())
}

/// A text field with its label above it, as wide as the card.
fn text(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.add(
        TextInput::new(value)
            .label(label)
            .desired_width(f32::INFINITY),
    );
}

#[cfg(test)]
#[path = "settings_dialog_tests.rs"]
mod tests;
