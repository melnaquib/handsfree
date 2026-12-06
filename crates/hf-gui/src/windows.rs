//! The Settings and About windows of the running tray app, as egui viewports of the one egui loop on
//! the main thread (Linux). They are not separate processes and need no second winit event loop: a
//! window exists while this state says so, and egui creates or closes the OS window to match.
//!
//! - One Settings window and one About window at a time: asking again focuses the open one.
//! - Closing a window (its button, Save, Cancel, or the title bar) only ends that viewport. The root
//!   window, the overlay and the app go on; only Quit ends `run`.
//! - Without the tray (`handsfree settings`, `handsfree about`), and on Wayland, the windows in
//!   `app.rs` are used, each in a process of its own (see `mainloop.rs`).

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

impl Windows {
    /// Whether the window is open.
    #[cfg(test)]
    pub(crate) fn is_open(&self, window: Window) -> bool {
        match window {
            Window::Settings => self.settings.is_some(),
            Window::About => self.about,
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

/// Bring a window to the front, restoring it when it is minimized.
fn focus(ctx: &egui::Context, id: egui::ViewportId) {
    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Focus);
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
