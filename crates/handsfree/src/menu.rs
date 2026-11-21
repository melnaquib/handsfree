//! The menu model: toolkit-neutral, shared by the egui window and, later, the
//! system tray (hf-kkz.1). Each later ticket adds its action here.

use crate::run_control::{transition, RunState};

/// What a menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MenuAction {
    /// Start or resume recording.
    Record,
    /// Pause recording.
    Pause,
    /// Stop recording.
    Stop,
    /// Open the Settings dialog.
    Settings,
    /// Show the About window.
    About,
    /// Open the user docs.
    Help,
    /// Stop handsfree.
    Quit,
}

/// One menu entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuItem {
    /// Text shown to the user.
    pub label: &'static str,
    /// What choosing it does.
    pub action: MenuAction,
}

/// The menu, in display order.
#[must_use]
pub fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem {
            label: "Record",
            action: MenuAction::Record,
        },
        MenuItem {
            label: "Pause",
            action: MenuAction::Pause,
        },
        MenuItem {
            label: "Stop",
            action: MenuAction::Stop,
        },
        MenuItem {
            label: "Settings…",
            action: MenuAction::Settings,
        },
        MenuItem {
            label: "About handsfree",
            action: MenuAction::About,
        },
        MenuItem {
            label: "Help",
            action: MenuAction::Help,
        },
        MenuItem {
            label: "Quit",
            action: MenuAction::Quit,
        },
    ]
}

/// Whether `action` can be chosen in `state`. Non-run actions are always enabled.
#[must_use]
pub fn is_enabled(action: MenuAction, state: RunState) -> bool {
    match action {
        MenuAction::Record | MenuAction::Pause | MenuAction::Stop => {
            transition(state, action).is_some()
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quit_is_present_exactly_once() {
        let n = menu_items()
            .iter()
            .filter(|i| i.action == MenuAction::Quit)
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn settings_is_present_once() {
        let n = menu_items()
            .iter()
            .filter(|i| i.action == MenuAction::Settings)
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn about_is_present_once() {
        let n = menu_items()
            .iter()
            .filter(|i| i.action == MenuAction::About)
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn help_is_present_once() {
        let n = menu_items()
            .iter()
            .filter(|i| i.action == MenuAction::Help)
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn labels_are_not_empty() {
        assert!(menu_items().iter().all(|i| !i.label.is_empty()));
    }

    #[test]
    fn run_items_follow_the_state() {
        assert!(is_enabled(MenuAction::Record, RunState::Idle));
        assert!(!is_enabled(MenuAction::Pause, RunState::Idle));
        assert!(!is_enabled(MenuAction::Stop, RunState::Idle));
        assert!(is_enabled(MenuAction::Pause, RunState::Recording));
        assert!(is_enabled(MenuAction::Record, RunState::Paused));
        assert!(is_enabled(MenuAction::Quit, RunState::Recording));
        assert!(is_enabled(MenuAction::Settings, RunState::Idle));
    }
}
