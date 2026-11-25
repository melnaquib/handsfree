//! The system tray: sets up the menu and connects each entry to a plain function.
//! It uses the StatusNotifierItem backend of `tray-icon` (D-Bus, no GTK). It has no tests: it
//! needs a desktop with a tray host.

use thiserror::Error;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// What an entry does when clicked.
pub type Handler = Box<dyn Fn() + Send + Sync>;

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

/// Show the tray with one entry per `(label, handler)`; keep the returned icon alive for as long
/// as it should stay. The click handler is process-global: call this once.
///
/// # Errors
/// The tray could not be created (no D-Bus session, no tray host, ...). The caller logs it.
pub fn start(entries: Vec<(&'static str, Handler)>) -> Result<TrayIcon, TrayError> {
    let menu = Menu::new();
    for (index, (label, _)) in entries.iter().enumerate() {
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
        let handler = event
            .id
            .as_ref()
            .parse::<usize>()
            .ok()
            .and_then(|i| entries.get(i));
        if let Some((_, handler)) = handler {
            handler();
        }
    }));
    Ok(tray)
}
