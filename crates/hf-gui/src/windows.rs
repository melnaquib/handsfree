//! The Status, Settings and About windows of the running tray app, as egui viewports of the one egui loop on
//! the main thread (Linux). They are not separate processes and need no second winit event loop: a
//! window exists while this state says so, and egui creates or closes the OS window to match.
//!
//! - One Status, one Settings and one About window at a time: asking again focuses the open one.
//! - Closing a window (its button, Save, Cancel, or the title bar) only ends that viewport. The root
//!   window, the overlay and the app go on; only Quit ends `run`.
//! - Dialogs always run in this process, as viewports (never in another process). The windows in
//!   `app.rs` are only for the test commands `handsfree test settings` and `handsfree test about`.

use crate::about;
use crate::app::theme;
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use eframe::egui;
use hf_config::{settings_path, Settings};

/// The windows the tray can open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Window {
    /// The Settings dialog.
    Settings,
    /// The About box.
    About,
    /// The status window with the run log. Where the root window is itself the status window
    /// (Wayland) this restores and focuses the root window instead of opening a viewport.
    Status,
}

/// What asking for a window did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opened {
    /// A new window will appear.
    New,
    /// It was already open; it will be brought to the front.
    Focused,
    /// It could not be opened (the settings file could not be read).
    Failed,
}

/// Which of the tray's windows are open.
#[derive(Default)]
pub(crate) struct Windows {
    settings: Option<SettingsDialog>,
    about: bool,
    about_minimized: bool,
    focus_settings: bool,
    focus_about: bool,
    /// The root window is the status window (it is always there; opening it restores it).
    root_is_status: bool,
    /// The Status viewport is open (not used when the root is the status window).
    status: bool,
    focus_status: bool,
    /// Focus the root (status) window at the next frame.
    restore_root: bool,
}

fn settings_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("handsfree settings window")
}

fn about_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("handsfree about window")
}

fn builder(title: &str, size: [f32; 2]) -> egui::ViewportBuilder {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(size);
    if let Some((rgba, width, height)) = crate::app::icon_rgba() {
        viewport = viewport.with_icon(egui::IconData {
            rgba,
            width,
            height,
        });
    }
    viewport
}

fn status_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("handsfree status window")
}

impl Windows {
    /// The windows of a loop whose root window is the status window (`root_is_status`) or the
    /// hidden overlay window.
    pub(crate) fn new(root_is_status: bool) -> Self {
        Self {
            root_is_status,
            ..Self::default()
        }
    }

    /// Whether the window is open.
    #[cfg(test)]
    pub(crate) fn is_open(&self, window: Window) -> bool {
        match window {
            Window::Settings => self.settings.is_some(),
            Window::About => self.about,
            Window::Status => self.root_is_status || self.status,
        }
    }

    /// Open `window`, or focus it when it is already open. `minimized` only matters for a new
    /// window (the About window waits in the dock at start).
    pub(crate) fn open(&mut self, window: Window, minimized: bool) -> Opened {
        match window {
            Window::Settings => {
                if self.settings.is_some() {
                    self.focus_settings = true;
                    return Opened::Focused;
                }
                let loaded = settings_path().map_err(|e| e.to_string()).and_then(|path| {
                    Settings::load_from(&path)
                        .map(|s| SettingsDialog::new(&s, path))
                        .map_err(|e| e.to_string())
                });
                match loaded {
                    Ok(dialog) => {
                        self.settings = Some(dialog);
                        Opened::New
                    }
                    Err(e) => {
                        tracing::warn!("the settings window could not open: {e}");
                        Opened::Failed
                    }
                }
            }
            Window::Status => {
                if self.root_is_status {
                    self.restore_root = true;
                    return Opened::Focused;
                }
                if self.status {
                    self.focus_status = true;
                    return Opened::Focused;
                }
                self.status = true;
                Opened::New
            }
            Window::About => {
                if self.about {
                    self.focus_about = true;
                    return Opened::Focused;
                }
                self.about = true;
                self.about_minimized = minimized;
                Opened::New
            }
        }
    }

    /// Open the Settings window on this dialog (tests use it to avoid the user's settings file).
    #[cfg(test)]
    pub(crate) fn open_settings_with(&mut self, dialog: SettingsDialog) {
        self.settings = Some(dialog);
    }

    /// Draw the open windows as viewports of `ctx` and close the ones the user is done with. Call
    /// it every frame of the root window.
    pub(crate) fn show(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.restore_root) {
            focus_root(ctx);
        }
        if self.status {
            if std::mem::take(&mut self.focus_status) {
                focus(ctx, status_id());
            }
            let done = ctx.show_viewport_immediate(
                status_id(),
                builder("handsfree status", [560.0, 380.0]),
                |ui, _class| {
                    theme(ui.ctx());
                    let wanted = ui.input(|i| i.viewport().close_requested());
                    crate::status::show(ui);
                    wanted
                },
            );
            if done {
                self.status = false;
            }
        }
        if let Some(dialog) = &mut self.settings {
            if std::mem::take(&mut self.focus_settings) {
                focus(ctx, settings_id());
            }
            let done = ctx.show_viewport_immediate(
                settings_id(),
                builder("handsfree settings", [520.0, 620.0]),
                |ui, _class| {
                    theme(ui.ctx());
                    let wanted = ui.input(|i| i.viewport().close_requested());
                    let event = dialog.ui(ui);
                    wanted || event != DialogEvent::None
                },
            );
            if done {
                self.settings = None;
            }
        }
        if self.about {
            if std::mem::take(&mut self.focus_about) {
                focus(ctx, about_id());
            }
            let done = ctx.show_viewport_immediate(
                about_id(),
                builder("About handsfree", [360.0, 330.0]),
                |ui, _class| {
                    theme(ui.ctx());
                    let wanted = ui.input(|i| i.viewport().close_requested());
                    about::show(ui) || wanted
                },
            );
            if done {
                self.about = false;
            } else if std::mem::take(&mut self.about_minimized) {
                // The window exists now: it waits in the dock.
                ctx.send_viewport_cmd_to(about_id(), egui::ViewportCommand::Minimized(true));
            }
        }
    }
}

/// Ask for the status root window to come forward. Best effort: Wayland may refuse to raise a
/// window, so it also requests the user's attention.
fn focus_root(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
        egui::UserAttentionType::Informational,
    ));
}

/// Bring a window to the front, restoring it when it is minimized.
fn focus(ctx: &egui::Context, id: egui::ViewportId) {
    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Focus);
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
