# Research: Highlight overlay

## Spike: does an egui viewport work as a click-through overlay, and with a hidden root window?

Environment of the spike: Linux, no display (`DISPLAY` and `WAYLAND_DISPLAY` unset), no Xvfb, Xephyr or xdotool installed. The spike is therefore a read of the vendored sources (eframe 0.37.0, egui 0.37.0, egui-winit 0.37.0, winit 0.30.13), not a run. Nothing below was seen on screen.

### R1 Viewport settings exist and are applied at window creation (verified in source)
`egui::ViewportBuilder` has `with_position`, `with_inner_size`, `with_decorations(false)`, `with_transparent(true)`, `with_always_on_top()` (window level), `with_mouse_passthrough(true)`, `with_taskbar(false)`, `with_resizable(false)` and `with_active(false)`. egui-winit applies `mouse_passthrough` with `window.set_cursor_hittest(!passthrough)` at creation and on update. Transparency also needs the app to return a transparent `clear_color`, otherwise eframe paints the opaque panel colour.

### R2 Hidden root window: not needed and risky (decision)
eframe starts the root window invisible until the first frame is painted, then shows it. A root that stays invisible is treated by `is_invisible_or_minimized` and painted by a special, throttled path (on Windows invisible windows get no `RedrawRequested`). The repo's own GUI notes say Wayland never redraws a hidden or minimized window. Drawing the overlay as a child viewport of a hidden root would depend on that path and on each platform's behaviour, which cannot be checked here. Decision: the overlay is the root window of its own short-lived process (`handsfree highlight ...`), exactly like Settings and About. Result: the "hidden root" question does not arise, and no window needs hiding. A later in-process, multi-rectangle design can revisit it with a real display.

### R3 Platform expectations
- Windows: layered transparent window through `set_cursor_hittest`; always-on-top works. Expected to work.
- macOS: `ignoresMouseEvents`; floating window level. Expected to work. winit needs the main thread, which a separate process gives.
- X11: passthrough through an empty input region; always-on-top through `_NET_WM_STATE_ABOVE`; absolute position honoured. Transparency needs a compositing manager. Expected to work.
- Wayland: no client-side absolute position, no always-on-top, with xdg-toplevel. wlr-layer-shell (smithay-client-toolkit + tiny-skia, as computer-use-linux does) is the proper route on wlroots compositors; GNOME needs an extension. Both are other tickets.

### R4 Detecting Wayland without a window
Winit prefers Wayland whenever `WAYLAND_DISPLAY` is set, and a Wayland session also sets `XDG_SESSION_TYPE=wayland` while exporting `DISPLAY` for XWayland. An XWayland window would take an absolute position but compositors such as mutter ignore always-on-top for it and its coordinates disagree with native Wayland windows, so it would draw a wrong window. Rule: unsupported when `XDG_SESSION_TYPE` is `wayland` or `WAYLAND_DISPLAY` is non-empty; on Linux otherwise supported only when `DISPLAY` is non-empty. Windows and macOS are supported without checks. A pure function over an environment lookup, unit-tested.

### R5 Not verified (needs a real desktop)
Everything about actual pixels: transparency with the chosen clear colour, click-through, always-on-top, no taskbar entry, position on scaled and multi-monitor setups, behaviour on tiling X11 window managers (they may tile the window despite the hints).
