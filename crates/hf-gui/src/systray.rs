//! The system tray (Linux): sets up the menu and connects each entry to a plain function. It has no
//! tests: it needs a desktop with a tray host.
//!
//! As in the `tray-icon` egui example, the tray needs GTK on Linux. There is no egui here: `run`
//! initializes GTK and runs its main loop on the calling thread until Quit. Settings and About start
//! as separate windows (see the crate docs). The highlight overlay window is started here too, on a
//! thread of its own (see `overlay.rs`); the "Highlight test" entry shows a demo item so the owner
//! can see it on a real desktop.

use crate::app::icon_rgba;
use crate::overlay::{highlight_show, start_overlay, OverlayItem};
use hf_brand::BRAND;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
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

/// A window process that may be running: the last one started.
type Slot = Arc<Mutex<Option<Child>>>;

/// The menu: the run controls (there is no run engine yet, so they do nothing), then Settings,
/// About, Help and Quit.
fn menu(settings: &Slot, about: &Slot) -> Vec<Item> {
    let nothing = || -> Handler { Box::new(|| {}) };
    let opener = |slot: &Slot, args: &'static [&'static str]| -> Handler {
        let slot = slot.clone();
        Box::new(move || open(&slot, args))
    };
    vec![
        Item::Text("⏺  Record", nothing()),
        Item::Text("⏸  Pause", nothing()),
        Item::Text("⏹  Stop", nothing()),
        Item::Text("↻  Reset", nothing()),
        Item::Separator,
        Item::Text("Highlight test", Box::new(highlight_test)),
        Item::Text("Settings…", opener(settings, &["settings"])),
        Item::Text("About handsfree", opener(about, &["about"])),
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

/// Show one demo item with a title and a description, in the saved highlight style, for its
/// default duration. A problem is a warning: the tray carries on.
fn highlight_test() {
    let highlight = hf_config::Settings::load()
        .map(|s| s.highlight)
        .unwrap_or_default();
    let style = highlight.style();
    let item = OverlayItem {
        x: 200,
        y: 200,
        w: 320,
        h: 160,
        title: "handsfree highlight".to_string(),
        descr: "This is the highlight test from the tray menu.".to_string(),
    };
    if let Err(e) = highlight_show(&[item], &style, style.default_duration) {
        tracing::warn!("the highlight test could not be shown: {e}");
    }
}

/// Start `handsfree <args>` (a window), unless the last one started is still open.
fn open(slot: &Mutex<Option<Child>>, args: &[&str]) {
    let Ok(mut open) = slot.lock() else { return };
    if open
        .as_mut()
        .is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    {
        return;
    }
    let started = std::env::current_exe().and_then(|exe| {
        Command::new(exe)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
    });
    match started {
        Ok(child) => *open = Some(child),
        Err(e) => tracing::warn!("the {} window could not start: {e}", args[0]),
    }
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
    // No overlay (Wayland, no display) is not a tray failure.
    if let Err(e) = start_overlay() {
        tracing::warn!("{e}; highlights are not drawn by the tray app");
    }
    let (settings, about) = (Slot::default(), Slot::default());
    // The About window is there from the start, minimized, so it is in the dock.
    open(&about, &["about", "minimized"]);
    let items = menu(&settings, &about);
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
