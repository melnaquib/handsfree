//! The system tray icon, built only with `RUSTFLAGS="--cfg hf_tray"`. It uses the
//! StatusNotifierItem backend of `tray-icon` (D-Bus, no GTK) and is a thin layer over
//! [`crate::tray`]: the menu comes from [`tray_entries`], a click is mapped by [`action_for`]
//! and sent to the window app. It has no tests: it needs a desktop with a tray host.

use std::sync::Mutex;

use thiserror::Error;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::app::TrayView;
use crate::menu::MenuAction;
use crate::run_control::RunState;
use crate::tray::{action_for, tray_entries, TraySender};

/// Why the tray could not start.
#[derive(Debug, Error)]
pub enum TrayError {
    /// The icon image was rejected.
    #[error("tray icon image: {0}")]
    Icon(String),
    /// The menu could not be built.
    #[error("tray menu: {0}")]
    Menu(String),
    /// The tray could not be created (no D-Bus session, no tray host, ...).
    #[error("tray: {0}")]
    Create(String),
}

/// The running tray; keeps the icon alive and updates the menu state.
pub struct TrayHandle {
    _icon: TrayIcon,
    items: Mutex<Vec<(String, MenuItem)>>,
}

impl std::fmt::Debug for TrayHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrayHandle").finish_non_exhaustive()
    }
}

/// A 16x16 filled circle, generated so no image file or decoder is needed.
fn icon() -> Result<Icon, TrayError> {
    const SIZE: u32 = 16;
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
            let inside = dx * dx + dy * dy <= 49.0;
            rgba.extend_from_slice(if inside {
                &[0x2d, 0x7d, 0xd2, 0xff]
            } else {
                &[0, 0, 0, 0]
            });
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).map_err(|e| TrayError::Icon(e.to_string()))
}

/// Starts the tray with the menu for `state`. A click is sent on `sender` and `wake` is called
/// with the action, so the window can act at once (a Quit must not wait for a frame that a
/// minimised window may never draw). The click handler is process-global: call this once.
///
/// # Errors
/// The tray could not be built or created; the caller logs it and carries on without a tray.
pub fn start(
    sender: TraySender,
    state: RunState,
    wake: Box<dyn Fn(MenuAction) + Send + Sync>,
) -> Result<TrayHandle, TrayError> {
    let menu = Menu::new();
    let mut items = Vec::new();
    for entry in tray_entries(state) {
        let item = MenuItem::with_id(
            MenuId::new(entry.id.clone()),
            entry.label,
            entry.enabled,
            None,
        );
        menu.append(&item)
            .map_err(|e| TrayError::Menu(e.to_string()))?;
        items.push((entry.id, item));
    }
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("handsfree")
        .with_icon(icon()?)
        .build()
        .map_err(|e| TrayError::Create(e.to_string()))?;
    // Only a tray that exists gets a click handler.
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if let Some(action) = action_for(event.id.as_ref()) {
            if sender.send(action) {
                wake(action);
            }
        }
    }));
    Ok(TrayHandle {
        _icon: tray,
        items: Mutex::new(items),
    })
}

impl TrayView for TrayHandle {
    fn set_state(&self, state: RunState) {
        let Ok(items) = self.items.lock() else { return };
        for entry in tray_entries(state) {
            if let Some((_, item)) = items.iter().find(|(id, _)| *id == entry.id) {
                item.set_enabled(entry.enabled);
            }
        }
    }
}
