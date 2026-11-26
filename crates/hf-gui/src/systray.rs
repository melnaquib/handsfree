//! The system tray (Linux): sets up the menu and connects each entry to a plain function. It has no
//! tests: it needs a desktop with a tray host.
//!
//! As in the `tray-icon` egui example, the tray needs GTK on Linux. There is no egui here: `run`
//! initializes GTK and runs its main loop on the calling thread until Quit. Settings and About start
//! as separate windows (see the crate docs).

use crate::app::icon_rgba;
use hf_brand::BRAND;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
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
#[error("system tray: {0}")]
pub struct TrayError(String);

/// The menu: the run controls (there is no run engine yet, so they do nothing), then Settings,
/// About, Help and Quit.
fn menu() -> Vec<Item> {
    let nothing = || -> Handler { Box::new(|| {}) };
    vec![
        Item::Text("⏺  Record", nothing()),
        Item::Text("⏸  Pause", nothing()),
        Item::Text("⏹  Stop", nothing()),
        Item::Text("↻  Reset", nothing()),
        Item::Separator,
        Item::Text("Settings…", window("settings")),
        Item::Text("About handsfree", window("about")),
        Item::Text(
            "Help",
            Box::new(|| {
                if let Err(e) = opener::open_browser(&BRAND.help) {
                    tracing::warn!("help could not be opened: {e}");
                }
            }),
        ),
        Item::Text("Quit", Box::new(gtk::main_quit)),
    ]
}

/// Start `handsfree <name>` (a window), unless the last one is still open.
fn window(name: &'static str) -> Handler {
    let open: Mutex<Option<Child>> = Mutex::new(None);
    Box::new(move || {
        let Ok(mut open) = open.lock() else { return };
        if open
            .as_mut()
            .is_some_and(|c| matches!(c.try_wait(), Ok(None)))
        {
            return;
        }
        let started = std::env::current_exe().and_then(|exe| {
            Command::new(exe)
                .arg(name)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
        });
        match started {
            Ok(child) => *open = Some(child),
            Err(e) => tracing::warn!("the {name} window could not start: {e}"),
        }
    })
}

fn icon() -> Result<Icon, TrayError> {
    let (rgba, width, height) = icon_rgba().ok_or_else(|| TrayError("icon".into()))?;
    Icon::from_rgba(rgba, width, height).map_err(|e| TrayError(e.to_string()))
}

/// Show the tray and block until Quit.
///
/// # Errors
/// GTK or the tray could not start (no display, no tray host).
pub fn run() -> Result<(), TrayError> {
    gtk::init().map_err(|e| TrayError(e.to_string()))?;
    let items = menu();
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
