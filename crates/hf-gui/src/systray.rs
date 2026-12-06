//! The system tray (Linux): sets up the menu on the GTK thread. The menu's order and messages are
//! tested; the tray itself is not (it needs a desktop with a tray host).
//!
//! As in the `tray-icon` egui example, the tray needs GTK on Linux, and GTK runs on a thread of its
//! own while egui has the main thread (see `mainloop.rs`). A menu entry does not act itself: it
//! sends a message to the main thread (Settings and About are windows of its egui loop). There is no egui here.

use crate::app::icon_rgba;
use crate::mainloop::{send, UiMsg};
use crate::windows::Window;
use hf_brand::BRAND;
use std::sync::mpsc::Sender;
use thiserror::Error;
use tray_icon::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};

/// What an entry does when clicked.
type Handler = Box<dyn Fn() + Send + Sync>;

/// One line of the menu.
enum Item {
    Text(&'static str, Handler),
    Separator,
}

/// Why the tray could not start.
#[derive(Debug, Error)]
#[error("{0}")]
pub struct TrayError(String);

/// The menu, top to bottom, in the usual tray order: Status, a separator, the run controls (there is
/// no run engine yet, so they do nothing), a separator, Settings…, the highlight test, a separator,
/// Help, About handsfree, a separator, and Quit last.
fn menu(tx: &Sender<UiMsg>) -> Vec<Item> {
    let nothing = || -> Handler { Box::new(|| {}) };
    let message = |msg: UiMsg| -> Handler {
        let tx = tx.clone();
        Box::new(move || send(&tx, msg.clone()))
    };
    vec![
        Item::Text("Status", message(UiMsg::Open(Window::Status))),
        Item::Separator,
        Item::Text("⏺  Record", nothing()),
        Item::Text("⏸  Pause", nothing()),
        Item::Text("⏹  Stop", nothing()),
        Item::Text("↻  Reset", nothing()),
        Item::Separator,
        Item::Text("Settings…", message(UiMsg::Open(Window::Settings))),
        Item::Text("Highlight test", message(UiMsg::HighlightTest)),
        Item::Separator,
        Item::Text(
            "Help",
            Box::new(|| {
                if let Err(e) = opener::open_browser(&BRAND.help) {
                    tracing::warn!("help could not be opened: {e}");
                }
            }),
        ),
        Item::Text("About handsfree", message(UiMsg::Open(Window::About))),
        Item::Separator,
        Item::Text("Quit", message(UiMsg::Quit)),
    ]
}

fn icon() -> Result<Icon, TrayError> {
    let (rgba, width, height) = icon_rgba().ok_or_else(|| TrayError("icon".into()))?;
    Icon::from_rgba(rgba, width, height).map_err(|e| TrayError(e.to_string()))
}

/// Show the tray and run GTK's main loop on the calling thread (not the main thread). It returns
/// only if the loop ends.
///
/// # Errors
/// GTK or the tray could not start (no display, no tray host).
pub fn run(tx: &Sender<UiMsg>) -> Result<(), TrayError> {
    gtk::init().map_err(|e| TrayError(e.to_string()))?;
    let items = menu(tx);
    let tray_menu = Menu::new();
    for (index, item) in items.iter().enumerate() {
        let item: Box<dyn IsMenuItem> = match item {
            Item::Text(label, _) => {
                Box::new(MenuItem::with_id(index.to_string(), *label, true, None))
            }
            Item::Separator => Box::new(PredefinedMenuItem::separator()),
        };
        tray_menu
            .append(item.as_ref())
            .map_err(|e| TrayError(e.to_string()))?;
    }
    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("handsfree")
        .with_icon(icon()?)
        .build()
        .map_err(|e| TrayError(e.to_string()))?;
    // Only a tray that exists gets a click handler.
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let item = event
            .id
            .as_ref()
            .parse::<usize>()
            .ok()
            .and_then(|i| items.get(i));
        if let Some(Item::Text(_, handler)) = item {
            handler();
        }
    }));
    gtk::main();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    /// The labels top to bottom, a separator as `-`.
    fn labels(items: &[Item]) -> Vec<&'static str> {
        items
            .iter()
            .map(|i| match i {
                Item::Text(label, _) => *label,
                Item::Separator => "-",
            })
            .collect()
    }

    #[test]
    fn the_menu_order_is_status_controls_settings_help_about_quit() {
        let (tx, _rx) = channel();
        assert_eq!(
            labels(&menu(&tx)),
            [
                "Status",
                "-",
                "⏺  Record",
                "⏸  Pause",
                "⏹  Stop",
                "↻  Reset",
                "-",
                "Settings…",
                "Highlight test",
                "-",
                "Help",
                "About handsfree",
                "-",
                "Quit",
            ]
        );
    }

    #[test]
    fn each_window_entry_sends_its_message_and_quit_sends_quit() {
        let (tx, rx) = channel();
        let items = menu(&tx);
        let press = |label: &str| {
            for item in &items {
                if let Item::Text(l, handler) = item {
                    if *l == label {
                        handler();
                    }
                }
            }
        };
        for (label, expected) in [
            ("Status", UiMsg::Open(Window::Status)),
            ("Settings…", UiMsg::Open(Window::Settings)),
            ("About handsfree", UiMsg::Open(Window::About)),
            ("Highlight test", UiMsg::HighlightTest),
            ("Quit", UiMsg::Quit),
        ] {
            press(label);
            assert_eq!(rx.try_recv().unwrap(), expected, "{label}");
        }
        // The run controls do nothing yet.
        press("⏺  Record");
        assert!(rx.try_recv().is_err());
    }
}
