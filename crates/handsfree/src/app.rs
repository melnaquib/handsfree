//! The egui application: a window with a menu built from [`crate::menu`].
//! It only controls handsfree itself; it adds no way to act on the desktop.

use crate::about::{self, AboutInfo};
use crate::approval::{self, ApprovalInbox};
use crate::help::{default_search_dirs, open_help, Opener, SystemOpener};
use crate::menu::{is_enabled, menu_items, MenuAction};
use crate::run_control::{transition, PlaceholderControl, RunControl, RunState};
use crate::settings::Settings;
use crate::settings_dialog::{DialogEvent, SettingsDialog};
use crate::tray::TrayReceiver;
use eframe::egui;
use std::fmt::Debug;
use std::path::PathBuf;

/// What the app asks the shell to do after a menu choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Nothing.
    None,
    /// Close the window and stop handsfree.
    Quit,
}

/// What the app tells the tray: the run state, so disabled items stay in step with the window.
pub trait TrayView: Debug {
    /// The run state changed.
    fn set_state(&self, state: RunState);
}

/// The handsfree window.
#[derive(Debug)]
pub struct HandsfreeApp {
    settings: Settings,
    settings_path: PathBuf,
    settings_dialog: Option<SettingsDialog>,
    about_open: bool,
    opener: Box<dyn Opener>,
    status: Option<String>,
    run_state: RunState,
    control: Box<dyn RunControl>,
    inbox: Option<ApprovalInbox>,
    tray_inbox: Option<TrayReceiver>,
    tray: Option<Box<dyn TrayView>>,
    tray_state: Option<RunState>,
}

impl HandsfreeApp {
    /// An app showing `settings`, which the Settings dialog saves to `settings_path`.
    #[must_use]
    pub fn new(settings: Settings, settings_path: PathBuf) -> Self {
        Self {
            settings,
            settings_path,
            settings_dialog: None,
            about_open: false,
            opener: Box::new(SystemOpener),
            status: None,
            run_state: RunState::Idle,
            control: Box::new(PlaceholderControl),
            inbox: None,
            tray_inbox: None,
            tray: None,
            tray_state: None,
        }
    }

    /// Whether the Settings dialog is open.
    #[must_use]
    pub fn settings_dialog_open(&self) -> bool {
        self.settings_dialog.is_some()
    }

    /// Use another opener (tests use a fake so nothing is launched).
    #[must_use]
    pub fn with_opener(mut self, opener: Box<dyn Opener>) -> Self {
        self.opener = opener;
        self
    }

    /// Show approval requests from `inbox`; only this dialog can answer them.
    #[must_use]
    pub fn with_inbox(mut self, inbox: ApprovalInbox) -> Self {
        self.inbox = Some(inbox);
        self
    }

    /// Take actions chosen in the system tray from `inbox`, and tell `view` the run state when it
    /// changes. Without a tray (it could not start, or is not built) the app is unchanged.
    #[must_use]
    pub fn with_tray(mut self, inbox: TrayReceiver, view: Option<Box<dyn TrayView>>) -> Self {
        self.tray_inbox = Some(inbox);
        self.tray = view;
        self
    }

    /// Apply what was chosen in the tray exactly as a click in the window would, then push a
    /// changed run state to the tray. Returns `Quit` if one of the actions was Quit.
    pub fn pump_tray(&mut self) -> Effect {
        let chosen = self
            .tray_inbox
            .as_ref()
            .map(TrayReceiver::drain)
            .unwrap_or_default();
        let mut effect = Effect::None;
        for action in chosen {
            if self.apply(action) == Effect::Quit {
                effect = Effect::Quit;
            }
        }
        if self.tray_state != Some(self.run_state) {
            if let Some(view) = &self.tray {
                view.set_state(self.run_state);
            }
            self.tray_state = Some(self.run_state);
        }
        effect
    }

    /// Use another run control (tests use a fake; the Run engine plugs in here).
    #[must_use]
    pub fn with_control(mut self, control: Box<dyn RunControl>) -> Self {
        self.control = control;
        self
    }

    /// Whether a recording is running or paused.
    #[must_use]
    pub fn run_state(&self) -> RunState {
        self.run_state
    }

    /// The last status message (for example a failed Help).
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// Whether the About window is open.
    #[must_use]
    pub fn about_open(&self) -> bool {
        self.about_open
    }

    /// Map a menu action to its effect.
    #[must_use]
    pub fn apply(&mut self, action: MenuAction) -> Effect {
        match action {
            MenuAction::Quit => Effect::Quit,
            MenuAction::Record | MenuAction::Pause | MenuAction::Stop => {
                if let Some(next) = transition(self.run_state, action) {
                    let result = match action {
                        MenuAction::Record => self.control.record(),
                        MenuAction::Pause => self.control.pause(),
                        _ => self.control.stop(),
                    };
                    match result {
                        Ok(()) => {
                            self.run_state = next;
                            self.status = None;
                        }
                        Err(e) => self.status = Some(format!("Run control failed: {e}")),
                    }
                }
                Effect::None
            }
            MenuAction::Help => {
                self.status = open_help(
                    self.opener.as_ref(),
                    &default_search_dirs(),
                    env!("CARGO_PKG_REPOSITORY"),
                )
                .err()
                .map(|e| format!("Help could not be opened: {e}"));
                Effect::None
            }
            MenuAction::About => {
                self.about_open = true;
                Effect::None
            }
            MenuAction::Settings => {
                if self.settings_dialog.is_none() {
                    self.settings_dialog = Some(SettingsDialog::new(
                        &self.settings,
                        self.settings_path.clone(),
                    ));
                }
                Effect::None
            }
        }
    }

    /// Draw the dialogs that are open.
    pub fn windows(&mut self, ctx: &egui::Context) {
        self.approval_window(ctx);
        self.about_window(ctx);
        self.settings_window(ctx);
    }

    fn approval_window(&mut self, ctx: &egui::Context) {
        let Some(inbox) = self.inbox.as_mut() else {
            return;
        };
        inbox.poll();
        // New requests can arrive at any time; egui only repaints on events.
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        let Some(request) = inbox.current().cloned() else {
            return;
        };
        let mut decision = None;
        egui::Window::new("Approval needed")
            .collapsible(false)
            .show(ctx, |ui| {
                decision = approval::show(ui, &request);
            });
        if let Some(d) = decision {
            inbox.decide(d);
        }
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        let mut open = true;
        let mut close = false;
        egui::Window::new("About").open(&mut open).show(ctx, |ui| {
            close = about::show(ui, &AboutInfo::current());
        });
        if close || !open {
            self.about_open = false;
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.settings_dialog.as_mut() else {
            return;
        };
        let mut open = true;
        let mut event = DialogEvent::None;
        egui::Window::new("Settings")
            .open(&mut open)
            .show(ctx, |ui| {
                event = dialog.ui(ui);
            });
        match event {
            DialogEvent::Saved(saved) => {
                self.settings = *saved;
                self.settings_dialog = None;
            }
            DialogEvent::Cancelled => self.settings_dialog = None,
            DialogEvent::None if !open => self.settings_dialog = None,
            DialogEvent::None => {}
        }
    }

    /// Draw the menu bar; returns the effect of a click, if any.
    pub fn menu_bar(&mut self, ui: &mut egui::Ui) -> Effect {
        let mut effect = Effect::None;
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("handsfree", |ui| {
                for item in menu_items() {
                    let enabled = is_enabled(item.action, self.run_state);
                    if ui
                        .add_enabled(enabled, egui::Button::new(item.label))
                        .clicked()
                    {
                        effect = self.apply(item.action);
                        ui.close();
                    }
                }
            });
        });
        effect
    }
}

impl eframe::App for HandsfreeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let from_menu = self.menu_bar(ui);
        let from_tray = self.pump_tray();
        if from_menu == Effect::Quit || from_tray == Effect::Quit {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ui.label("handsfree is running. MCP is served in the background.");
        if let Some(status) = &self.status {
            ui.colored_label(egui::Color32::RED, status);
        }
        self.windows(&ui.ctx().clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    fn app() -> HandsfreeApp {
        let path = std::env::temp_dir().join(format!("hf-app-test-{}.toml", std::process::id()));
        HandsfreeApp::new(Settings::default(), path)
    }

    #[derive(Debug, Clone, Default)]
    struct SeenStates(std::sync::Arc<std::sync::Mutex<Vec<RunState>>>);
    impl TrayView for SeenStates {
        fn set_state(&self, state: RunState) {
            if let Ok(mut v) = self.0.lock() {
                v.push(state);
            }
        }
    }

    #[test]
    fn tray_choices_are_applied_like_window_clicks_and_quit_is_reported() {
        let (tx, rx) = crate::tray::tray_channel();
        let mut a = app().with_tray(rx, None);
        assert!(tx.send(MenuAction::Record));
        assert_eq!(a.pump_tray(), Effect::None);
        assert_eq!(a.run_state(), RunState::Recording);
        assert!(tx.send(MenuAction::Pause));
        assert!(tx.send(MenuAction::Quit));
        assert_eq!(a.pump_tray(), Effect::Quit);
        assert_eq!(a.run_state(), RunState::Paused);
    }

    #[test]
    fn the_tray_is_told_the_state_once_per_change() {
        let (tx, rx) = crate::tray::tray_channel();
        let seen = SeenStates::default();
        let mut a = app().with_tray(rx, Some(Box::new(seen.clone())));
        let _ = a.pump_tray(); // first frame: initial state
        let _ = a.pump_tray(); // nothing changed
        assert!(tx.send(MenuAction::Record));
        let _ = a.pump_tray();
        let _ = a.pump_tray();
        let states = seen.0.lock().map(|v| v.clone()).unwrap_or_default();
        assert_eq!(states, [RunState::Idle, RunState::Recording]);
    }

    #[test]
    fn an_app_without_a_tray_pumps_nothing() {
        let mut a = app();
        assert_eq!(a.pump_tray(), Effect::None);
    }

    #[test]
    fn quit_action_asks_to_quit() {
        assert_eq!(app().apply(MenuAction::Quit), Effect::Quit);
    }

    #[test]
    fn settings_action_opens_the_dialog() {
        let mut a = app();
        assert!(!a.settings_dialog_open());
        assert_eq!(a.apply(MenuAction::Settings), Effect::None);
        assert!(a.settings_dialog_open());
    }

    #[derive(Debug, Default)]
    struct FakeOpener {
        opened: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        fail: bool,
    }
    impl Opener for FakeOpener {
        fn open(&self, target: &str) -> Result<(), String> {
            if self.fail {
                return Err("no opener".into());
            }
            self.opened.borrow_mut().push(target.to_string());
            Ok(())
        }
    }

    #[test]
    fn help_action_opens_a_target_with_the_opener() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let fake = FakeOpener {
            opened: opened.clone(),
            fail: false,
        };
        let mut a = app().with_opener(Box::new(fake));
        assert_eq!(a.apply(MenuAction::Help), Effect::None);
        assert_eq!(opened.borrow().len(), 1);
        assert!(a.status().is_none());
    }

    #[test]
    fn failed_help_shows_a_message() {
        let fake = FakeOpener {
            fail: true,
            ..FakeOpener::default()
        };
        let mut a = app().with_opener(Box::new(fake));
        let _ = a.apply(MenuAction::Help);
        assert_eq!(a.status(), Some("Help could not be opened: no opener"));
    }

    #[derive(Debug, Default)]
    struct FakeControl {
        calls: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
        fail: bool,
    }
    impl RunControl for FakeControl {
        fn record(&mut self) -> Result<(), String> {
            self.go("record")
        }
        fn pause(&mut self) -> Result<(), String> {
            self.go("pause")
        }
        fn stop(&mut self) -> Result<(), String> {
            self.go("stop")
        }
    }
    impl FakeControl {
        fn go(&mut self, name: &'static str) -> Result<(), String> {
            if self.fail {
                return Err("engine down".into());
            }
            self.calls.borrow_mut().push(name);
            Ok(())
        }
    }

    #[test]
    fn run_menu_drives_the_control_and_the_state() {
        let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let fake = FakeControl {
            calls: calls.clone(),
            fail: false,
        };
        let mut a = app().with_control(Box::new(fake));
        let _ = a.apply(MenuAction::Pause); // invalid while idle: ignored
        assert_eq!(a.run_state(), RunState::Idle);
        let _ = a.apply(MenuAction::Record);
        let _ = a.apply(MenuAction::Pause);
        assert_eq!(a.run_state(), RunState::Paused);
        let _ = a.apply(MenuAction::Record);
        let _ = a.apply(MenuAction::Stop);
        assert_eq!(a.run_state(), RunState::Idle);
        assert_eq!(*calls.borrow(), ["record", "pause", "record", "stop"]);
    }

    #[test]
    fn control_failure_keeps_the_state_and_shows_a_message() {
        let fake = FakeControl {
            fail: true,
            ..FakeControl::default()
        };
        let mut a = app().with_control(Box::new(fake));
        let _ = a.apply(MenuAction::Record);
        assert_eq!(a.run_state(), RunState::Idle);
        assert_eq!(a.status(), Some("Run control failed: engine down"));
    }

    #[test]
    fn pause_and_stop_are_disabled_while_idle() {
        let mut a = app();
        let mut harness = Harness::new_ui(|ui| {
            a.menu_bar(ui);
        });
        harness.get_by_label("handsfree").click();
        harness.run();
        assert!(harness.get_by_label("Pause").accesskit_node().is_disabled());
        assert!(harness.get_by_label("Stop").accesskit_node().is_disabled());
        assert!(!harness
            .get_by_label("Record")
            .accesskit_node()
            .is_disabled());
    }

    #[test]
    fn a_request_shows_the_dialog_and_only_the_dialog_can_answer() {
        use crate::approval::{channel, ApprovalKind, Decision};
        let (requester, inbox) = channel();
        let mut a = app().with_inbox(inbox);
        let ticket = requester.request(ApprovalKind::Approve, "Run the macro?");
        assert_eq!(ticket.try_decision(), None);
        let mut harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        harness.run();
        let _ = harness.get_by_label("Run the macro?");
        harness.get_by_label("Approve").click();
        harness.run();
        drop(harness);
        assert_eq!(ticket.try_decision(), Some(Decision::Approved));
    }

    #[test]
    fn about_action_opens_one_window_and_shows_the_version() {
        let mut a = app();
        assert_eq!(a.apply(MenuAction::About), Effect::None);
        assert_eq!(a.apply(MenuAction::About), Effect::None);
        assert!(a.about_open());
        let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        let _ = harness.get_by_label(&format!("Version {}", AboutInfo::current().version));
    }

    #[test]
    fn open_dialog_is_shown_headless() {
        let mut a = app();
        let _ = a.apply(MenuAction::Settings);
        let harness = Harness::new_ui(|ui| a.windows(&ui.ctx().clone()));
        let _ = harness.get_by_label("Save");
    }

    /// Headless: no window and no display needed.
    #[test]
    fn menu_shows_quit() {
        let mut app = app();
        let mut harness = Harness::new_ui(|ui| {
            app.menu_bar(ui);
        });
        harness.get_by_label("handsfree").click();
        harness.run();
        harness.get_by_label("Quit");
        harness.get_by_label("Settings…");
        harness.get_by_label("About handsfree");
        harness.get_by_label("Help");
    }
}
