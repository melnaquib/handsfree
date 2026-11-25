//! The system tray: the only menu handsfree has. A click is sent to the window as an [`Action`].
//! It uses the StatusNotifierItem backend of `tray-icon` (D-Bus, no GTK).

use std::sync::mpsc::Sender;

use thiserror::Error;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// What a tray entry asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Open the Settings dialog.
    Settings,
    /// Open the About window.
    About,
    /// Open the help.
    Help,
    /// Close the window and stop handsfree.
    Quit,
}

/// The tray menu, in order. An entry's id is its [`Action`]'s index here.
const ENTRIES: [(Action, &str); 4] = [
    (Action::Settings, "Settings…"),
    (Action::About, "About handsfree"),
    (Action::Help, "Help"),
    (Action::Quit, "Quit"),
];

fn action_for(id: &str) -> Option<Action> {
    ENTRIES.get(id.parse::<usize>().ok()?).map(|(a, _)| *a)
}

/// Why the tray could not start.
#[derive(Debug, Error)]
#[error("system tray: {0}")]
pub struct TrayError(String);

/// A 16x16 filled circle, generated so no image file or decoder is needed.
fn icon() -> Result<Icon, TrayError> {
    const SIZE: u32 = 16;
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
            rgba.extend_from_slice(if dx * dx + dy * dy <= 49.0 {
                &[0x2d, 0x7d, 0xd2, 0xff]
            } else {
                &[0, 0, 0, 0]
            });
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).map_err(|e| TrayError(e.to_string()))
}

/// Show the tray; keep the returned icon alive for as long as it should stay. A click is sent on
/// `sender` and `wake` is called with the action so the window reacts at once (a Quit must not
/// wait for a frame that a minimised window may never draw). The click handler is
/// process-global: call this once.
///
/// # Errors
/// The tray could not be created (no D-Bus session, no tray host, ...). The caller logs it.
pub fn start(
    sender: Sender<Action>,
    wake: impl Fn(Action) + Send + Sync + 'static,
) -> Result<TrayIcon, TrayError> {
    let menu = Menu::new();
    for (index, (_, label)) in ENTRIES.iter().enumerate() {
        let item = MenuItem::with_id(index.to_string(), *label, true, None);
        menu.append(&item).map_err(|e| TrayError(e.to_string()))?;
    }
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("handsfree")
        .with_icon(icon()?)
        .build()
        .map_err(|e| TrayError(e.to_string()))?;
    // Only a tray that exists gets a click handler.
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if let Some(action) = action_for(event.id.as_ref()) {
            if sender.send(action).is_ok() {
                wake(action);
            }
        }
    }));
    Ok(tray)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_is_settings_about_help_quit_and_ids_map_back() {
        let actions: Vec<_> = ENTRIES.iter().map(|(a, _)| *a).collect();
        assert_eq!(
            actions,
            [Action::Settings, Action::About, Action::Help, Action::Quit]
        );
        for (i, (action, label)) in ENTRIES.iter().enumerate() {
            assert!(!label.is_empty());
            assert_eq!(action_for(&i.to_string()), Some(*action));
        }
        assert_eq!(action_for("4"), None);
        assert_eq!(action_for("x"), None);
    }
}
