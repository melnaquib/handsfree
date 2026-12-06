//! The system tray (Linux): sets up the menu on the GTK thread. It has no tests: it needs a desktop
//! with a tray host.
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

/// The menu: the run controls (there is no run engine yet, so they do nothing), then the highlight
/// test, Settings, About, Help and Quit.
fn menu(tx: &Sender<UiMsg>) -> Vec<Item> {
    let nothing = || -> Handler { Box::new(|| {}) };
    let message = |msg: UiMsg| -> Handler {
        let tx = tx.clone();
        Box::new(move || send(&tx, msg.clone()))
    };
    vec![
        Item::Text("⏺  Record", nothing()),
        Item::Text("⏸  Pause", nothing()),
        Item::Text("⏹  Stop", nothing()),
        Item::Text("↻  Reset", nothing()),
        Item::Separator,
        Item::Text("Highlight test", message(UiMsg::HighlightTest)),
        Item::Text("Settings…", message(UiMsg::Open(Window::Settings))),
        Item::Text("About handsfree", message(UiMsg::Open(Window::About))),
        Item::Text(
            "Help",
            Box::new(|| {
                if let Err(e) = opener::open_browser(&BRAND.help) {
                    tracing::warn!("help could not be opened: {e}");
                }
            }),
        ),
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
