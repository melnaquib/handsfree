//! The toolkit-neutral half of the system tray: which entries the tray menu shows, which
//! action an entry stands for, and the channel that carries a chosen action to the window app.
//!
//! The tray icon itself (`tray_backend`, built only with `--cfg hf_tray`) is a thin layer over
//! this module, so everything that can be tested without a display is tested here.

use std::sync::mpsc::{channel, Receiver, Sender};

use crate::menu::{is_enabled, menu_items, MenuAction};
use crate::run_control::RunState;

/// One entry of the tray menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayEntry {
    /// Stable id of the entry: its index in [`menu_items`]. The tray hands it back on a click.
    pub id: String,
    /// Text shown to the user.
    pub label: &'static str,
    /// What choosing the entry does.
    pub action: MenuAction,
    /// Whether the entry can be chosen in the current run state.
    pub enabled: bool,
}

/// The tray menu for `state`: every item of [`menu_items`], in order, with the same enabled
/// rule as the window's menu.
#[must_use]
pub fn tray_entries(state: RunState) -> Vec<TrayEntry> {
    menu_items()
        .into_iter()
        .enumerate()
        .map(|(index, item)| TrayEntry {
            id: index.to_string(),
            label: item.label,
            action: item.action,
            enabled: is_enabled(item.action, state),
        })
        .collect()
}

/// The action behind a tray entry id, or `None` for an id that is not an entry.
#[must_use]
pub fn action_for(id: &str) -> Option<MenuAction> {
    let index: usize = id.parse().ok()?;
    menu_items().get(index).map(|item| item.action)
}

/// The sending half of the tray channel; the tray backend owns it.
#[derive(Debug, Clone)]
pub struct TraySender(Sender<MenuAction>);

impl TraySender {
    /// Sends a chosen action to the window app. Returns `false` when the app is gone; it never
    /// panics, so a late tray event cannot stop handsfree.
    pub fn send(&self, action: MenuAction) -> bool {
        self.0.send(action).is_ok()
    }
}

/// The receiving half of the tray channel; the window app owns it.
#[derive(Debug)]
pub struct TrayReceiver(Receiver<MenuAction>);

impl TrayReceiver {
    /// Everything chosen since the last call, oldest first, without blocking.
    #[must_use]
    pub fn drain(&self) -> Vec<MenuAction> {
        self.0.try_iter().collect()
    }
}

/// A new tray channel.
#[must_use]
pub fn tray_channel() -> (TraySender, TrayReceiver) {
    let (tx, rx) = channel();
    (TraySender(tx), TrayReceiver(rx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_follow_the_menu_model_in_order() {
        let items = menu_items();
        let entries = tray_entries(RunState::Idle);
        assert_eq!(entries.len(), items.len());
        for (entry, item) in entries.iter().zip(&items) {
            assert_eq!(entry.label, item.label);
            assert_eq!(entry.action, item.action);
        }
    }

    #[test]
    fn entry_enabled_flags_follow_the_run_state() {
        let enabled = |state, action| {
            tray_entries(state)
                .into_iter()
                .find(|e| e.action == action)
                .map(|e| e.enabled)
        };
        assert_eq!(enabled(RunState::Idle, MenuAction::Record), Some(true));
        assert_eq!(enabled(RunState::Idle, MenuAction::Pause), Some(false));
        assert_eq!(enabled(RunState::Recording, MenuAction::Pause), Some(true));
        assert_eq!(enabled(RunState::Recording, MenuAction::Quit), Some(true));
    }

    #[test]
    fn every_entry_id_maps_back_to_its_action() {
        for entry in tray_entries(RunState::Idle) {
            assert_eq!(action_for(&entry.id), Some(entry.action), "{}", entry.id);
        }
    }

    #[test]
    fn ids_are_unique() {
        let entries = tray_entries(RunState::Idle);
        let mut ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), entries.len());
    }

    #[test]
    fn unknown_ids_have_no_action() {
        for id in ["", "999", "-1", "Record", "1 "] {
            assert_eq!(action_for(id), None, "{id:?}");
        }
    }

    #[test]
    fn the_channel_keeps_order_and_drains_without_blocking() {
        let (tx, rx) = tray_channel();
        assert!(rx.drain().is_empty());
        assert!(tx.send(MenuAction::Record));
        assert!(tx.send(MenuAction::Stop));
        assert_eq!(rx.drain(), [MenuAction::Record, MenuAction::Stop]);
        assert!(rx.drain().is_empty());
    }

    #[test]
    fn sending_after_the_app_is_gone_reports_false() {
        let (tx, rx) = tray_channel();
        drop(rx);
        assert!(!tx.send(MenuAction::Quit));
    }
}
