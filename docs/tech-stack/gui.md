# GUI principles

Status: draft.

The GUI controls handsfree itself (tray, About, Settings, message boxes). It adds no way to act on the desktop. It lives in `hf-gui`; other crates call its public functions.

## Rules
1. **Library first.** Start from the library's own example (links in [tech-stack](README.md)) and keep its shape. Do not wrap a library type in one of ours (buttons, icons, dialogs, menus, handles). Use `egui`, `eframe`, `rfd`, `tray-icon` and `opener` as they are.
2. **Plain functions.** A menu entry runs a plain function. A dialog is a function call (`ask`, `confirm`). No traits for one implementation, no handle or approver structs, no placeholder implementations.
3. **One home per thing.** `systray.rs` owns the tray and its menu. `app.rs` starts the two windows. Each window is one file.
4. **Brand comes from `hf-brand`.** Names, links and icons are never copied into code ([naming](../naming.md)).
5. **No gate-only builds.** Nothing the user needs sits behind a `cfg` that the quality gate does not compile. A platform difference is a `cfg(target_os)` branch with both sides built where possible.
6. **Done means run.** A GUI or tray change is finished only after the app was started on a real desktop and the result was seen (see [CONTRIBUTING](../../CONTRIBUTING.md)).

## Platform notes
- Linux: the tray needs GTK, as in the `tray-icon` egui example. `hf_gui::run` runs GTK on the calling thread until Quit; there is no egui in the tray process.
- Settings and About are separate short-lived windows (`handsfree settings`, `handsfree about`), started by the tray. Wayland never redraws a hidden or minimized window and cannot un-minimize one, so a hidden or minimized root window cannot work there.
- Ubuntu GNOME shows the tray through the `ubuntu-appindicators` extension. A tray menu has text items, separators, checkmarks and submenus only; icons on items are not exported by the GTK backend.
- Other platforms: the tray reports "unsupported" until it is ported.

## Highlight overlay (GNOME)
GNOME's Mutter has no layer-shell and apps cannot place or raise windows, so the highlight is drawn by a GNOME Shell extension (`crates/handsfree/extension/`, GJS, GNOME 45 module style, Wayland and X11).
- The extension draws a non-reactive `St.Widget` with `Main.layoutManager.addTopChrome(widget, {affectsInputRegion: false})` and exports `io.github.melnaquib.handsfree.Highlight` on the session bus, object path `/io/github/melnaquib/handsfree/Highlight`: `Show(x, y, w, h)` (four `int32`, screen pixels) and `Hide()`.
- `handsfree::highlight` is the client. `Overlay` swallows a missing overlay (one warning per episode, no failed run). Calls go through the `gdbus` tool behind the `Highlighter` trait because `zbus` is not an approved dependency; a `zbus` client replaces `GdbusHighlighter` without touching callers. Other connection options considered: Unix socket, subprocess pipe, file watch.
- The extension files are embedded in the binary with `include_str!`; `handsfree doctor` writes them (only when changed) and runs `gnome-extensions enable`. Wayland needs a log out and in once.
- Not tested on a real GNOME session: the GJS code in a running Shell, click-through, stacking above fullscreen windows, the log-out step. Unit tests cover rectangle validation, the `gdbus` command, the once-per-episode warning, the doctor install in a temporary directory, and text checks on the extension. Done means run: the owner confirms on Ubuntu GNOME.
