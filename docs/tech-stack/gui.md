# GUI principles

Status: draft.

The GUI controls handsfree itself (tray, About, Settings, message boxes). It adds no way to act on the desktop. It lives in `hf-gui`; other crates call its public functions.

## Rules
1. **Library first.** Start from the library's own example (links in [tech-stack](README.md)) and keep its shape. Do not wrap a library type in one of ours (buttons, icons, dialogs, menus, handles). Use `egui`, `eframe`, `rfd`, `tray-icon` and `opener` as they are.
2. **Plain functions.** A menu entry runs a plain function. A dialog is a function call (`ask`, `confirm`). No traits for one implementation, no handle or approver structs, no placeholder implementations.
3. **One home per thing.** `systray.rs` owns the tray and its menu. `app.rs` only starts eframe and routes the menu's actions to windows. Each window is one file.
4. **Brand comes from `hf-brand`.** Names, links and icons are never copied into code ([naming](../naming.md)).
5. **No gate-only builds.** Nothing the user needs sits behind a `cfg` that the quality gate does not compile. A platform difference is a `cfg(target_os)` branch with both sides built where possible.
6. **Done means run.** A GUI or tray change is finished only after the app was started on a real desktop and the result was seen (see [CONTRIBUTING](../../CONTRIBUTING.md)).

## Platform notes
- Linux: eframe (winit) does not use GTK; the tray needs it. The tray runs on its own thread with the GTK main loop, as in the `tray-icon` egui example.
- Ubuntu GNOME shows the tray through the `ubuntu-appindicators` extension.
- The root window is hidden; About and Settings are windows of their own. Wayland may not redraw a hidden window: check on the real desktop.
