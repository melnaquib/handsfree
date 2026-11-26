//! The system tray: sets up the menu and connects each entry to a plain function. It has no
//! tests of the tray itself: it needs a desktop with a tray host.
//!
//! As in the `tray-icon` egui example: on Linux eframe (winit) does not use GTK but the tray needs
//! it, so the tray lives on its own thread that runs the GTK main loop; elsewhere it is created
//! on the thread that runs eframe.

use eframe::egui;
use hf_brand::{BRAND, ICON_PNG};
use std::sync::mpsc::Sender;
use thiserror::Error;
use tray_icon::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Keeps the tray alive; drop it and (off Linux) the icon goes.
pub struct Tray {
    #[cfg(not(target_os = "linux"))]
    _icon: TrayIcon,
}

/// What an entry does when clicked.
type Handler = Box<dyn Fn() + Send + Sync>;

/// What the tray menu asks the app window to do.
pub enum Action {
    About,
    Settings,
    Quit,
}

/// One line of the menu.
enum Item {
    /// A text entry.
    Text(&'static str, Handler),
    Separator,
}

/// The menu: the run controls (icons only; there is no run engine yet, so they do nothing), then
/// Settings, About and Quit, which send an action and wake the app, then Help, which acts directly.
fn menu(actions: &Sender<Action>, ctx: &egui::Context) -> Vec<Item> {
    let send = |action: fn() -> Action| -> Handler {
        let (actions, ctx) = (actions.clone(), ctx.clone());
        Box::new(move || {
            let _ = actions.send(action());
            ctx.request_repaint();
        })
    };
    let nothing = || -> Handler { Box::new(|| {}) };
    vec![
        Item::Text("⏺  Record", nothing()),
        Item::Text("⏸  Pause", nothing()),
        Item::Text("⏹  Stop", nothing()),
        Item::Text("↻  Reset", nothing()),
        Item::Separator,
        Item::Text("Settings…", send(|| Action::Settings)),
        Item::Text("About handsfree", send(|| Action::About)),
        Item::Text(
            "Help",
            Box::new(|| {
                if let Err(e) = opener::open_browser(&BRAND.help) {
                    tracing::warn!("help could not be opened: {e}");
                }
            }),
        ),
        Item::Text("Quit", send(|| Action::Quit)),
    ]
}

/// Why the tray could not start.
#[derive(Debug, Error)]
#[error("system tray: {0}")]
pub struct TrayError(String);

/// A PNG as RGBA pixels with its width and height.
fn decode(png_bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), TrayError> {
    let fail = |e: png::DecodingError| TrayError(format!("icon: {e}"));
    let mut reader = png::Decoder::new(std::io::Cursor::new(png_bytes))
        .read_info()
        .map_err(fail)?;
    let mut pixels = vec![0; reader.output_buffer_size().unwrap_or_default()];
    let info = reader.next_frame(&mut pixels).map_err(fail)?;
    pixels.truncate(info.buffer_size());
    Ok((pixels, info.width, info.height))
}

/// The brand icon as RGBA pixels with its width and height.
pub fn icon_rgba() -> Result<(Vec<u8>, u32, u32), TrayError> {
    decode(ICON_PNG)
}

fn icon(png_bytes: &[u8]) -> Result<Icon, TrayError> {
    let (rgba, width, height) = decode(png_bytes)?;
    Icon::from_rgba(rgba, width, height).map_err(|e| TrayError(e.to_string()))
}

/// Build the tray with the menu `items` and route clicks to their handlers. The click handler is
/// process-global: call this once.
fn build(items: Vec<Item>) -> Result<TrayIcon, TrayError> {
    let menu = Menu::new();
    for (index, item) in items.iter().enumerate() {
        let id = index.to_string();
        let item: Box<dyn IsMenuItem> = match item {
            Item::Text(label, _) => Box::new(MenuItem::with_id(id, *label, true, None)),
            Item::Separator => Box::new(PredefinedMenuItem::separator()),
        };
        menu.append(item.as_ref())
            .map_err(|e| TrayError(e.to_string()))?;
    }
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("handsfree")
        .with_icon(icon(ICON_PNG)?)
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
    Ok(tray)
}

/// Show the tray (see the module docs for the threading).
///
/// # Errors
/// The tray could not be created (no display, no tray host, ...). The caller logs it.
#[cfg(target_os = "linux")]
pub fn start(actions: &Sender<Action>, ctx: &egui::Context) -> Result<Tray, TrayError> {
    let items = menu(actions, ctx);
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let tray = gtk::init()
            .map_err(|e| TrayError(e.to_string()))
            .and_then(|()| build(items));
        let _ = sender.send(tray.as_ref().map(|_| ()).map_err(ToString::to_string));
        if let Ok(_tray) = tray {
            gtk::main();
        }
    });
    receiver
        .recv()
        .map_err(|e| TrayError(e.to_string()))?
        .map_err(TrayError)?;
    Ok(Tray {})
}

/// Show the tray (see the module docs for the threading).
///
/// # Errors
/// The tray could not be created. The caller logs it.
#[cfg(not(target_os = "linux"))]
pub fn start(actions: &Sender<Action>, ctx: &egui::Context) -> Result<Tray, TrayError> {
    Ok(Tray {
        _icon: build(menu(actions, ctx))?,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_brand_icon_decodes_to_rgba() {
        let (rgba, width, height) = super::icon_rgba().unwrap();
        assert_eq!((width, height), (64, 64));
        assert_eq!(rgba.len(), 64 * 64 * 4);
    }
}
