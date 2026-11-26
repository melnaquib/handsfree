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
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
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
}

/// The menu: About and Settings send an action and wake the app; Help and Quit act directly.
fn menu(actions: &Sender<Action>, ctx: &egui::Context) -> Vec<(&'static str, Handler)> {
    let send = |action: fn() -> Action| -> Handler {
        let (actions, ctx) = (actions.clone(), ctx.clone());
        Box::new(move || {
            let _ = actions.send(action());
            ctx.request_repaint();
        })
    };
    let ctx = ctx.clone();
    vec![
        ("Settings…", send(|| Action::Settings)),
        ("About handsfree", send(|| Action::About)),
        (
            "Help",
            Box::new(|| {
                if let Err(e) = opener::open_browser(&BRAND.help) {
                    tracing::warn!("help could not be opened: {e}");
                }
            }),
        ),
        (
            "Quit",
            Box::new(move || ctx.send_viewport_cmd(egui::ViewportCommand::Close)),
        ),
    ]
}

/// Why the tray could not start.
#[derive(Debug, Error)]
#[error("system tray: {0}")]
pub struct TrayError(String);

/// The brand icon as RGBA pixels with its width and height.
pub fn icon_rgba() -> Result<(Vec<u8>, u32, u32), TrayError> {
    let fail = |e: png::DecodingError| TrayError(format!("icon: {e}"));
    let mut reader = png::Decoder::new(std::io::Cursor::new(ICON_PNG))
        .read_info()
        .map_err(fail)?;
    let mut pixels = vec![0; reader.output_buffer_size().unwrap_or_default()];
    let info = reader.next_frame(&mut pixels).map_err(fail)?;
    pixels.truncate(info.buffer_size());
    Ok((pixels, info.width, info.height))
}

fn icon() -> Result<Icon, TrayError> {
    let (rgba, width, height) = icon_rgba()?;
    Icon::from_rgba(rgba, width, height).map_err(|e| TrayError(e.to_string()))
}

/// Build the tray with one entry per `(label, handler)` and route clicks to the handlers. The
/// click handler is process-global: call this once.
fn build(entries: Vec<(&'static str, Handler)>) -> Result<TrayIcon, TrayError> {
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

/// Show the tray (see the module docs for the threading).
///
/// # Errors
/// The tray could not be created (no display, no tray host, ...). The caller logs it.
#[cfg(target_os = "linux")]
pub fn start(actions: &Sender<Action>, ctx: &egui::Context) -> Result<Tray, TrayError> {
    let entries = menu(actions, ctx);
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let tray = gtk::init()
            .map_err(|e| TrayError(e.to_string()))
            .and_then(|()| build(entries));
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
