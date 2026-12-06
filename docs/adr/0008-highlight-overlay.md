# 0008. Highlight overlay: one API, an extension over D-Bus and an egui window in the tray

* Status: accepted
* Date: 2026-12-06
* Deciders: Mustafa

## Context and Problem Statement

handsfree must show the person where it is about to act. v1 had two unrelated pieces: a GNOME Shell extension called through the `gdbus` tool with a single rectangle, and an egui window that was a new process per call. Wayland gives an ordinary window no absolute position and no always-on-top, so each desktop needs its own drawing method, but callers want one call that takes several rectangles with names.

## Considered Candidates

1. **Keep `gdbus` and one process per egui window**
   * Pros: no new dependency, nothing to change.
   * Cons: one rectangle only, a process and a window start per call, no labels, no settings.
2. **`zbus` client for GNOME; egui on the main thread and GTK (the tray) on a thread of its own (chosen)**
   * Pros: typed D-Bus calls with a timeout, tested against a real daemon; one persistent egui window; the pattern of the `tray-icon` egui example; no extra windowing crate (no `winit` dependency, no `with_any_thread`); one `Overlay` entry point for both backends.
   * Cons: a direct `zbus` dependency (approved by the owner; already in the lock); the tray menu must reach the main thread through a channel; a panic on the GTK thread has to be detected.
3. **GTK on the main thread and egui on a thread of its own**
   * Pros: no change to the tray.
   * Cons: needs a direct `winit` dependency for `with_any_thread` (X11 only), and winit wants the main thread on other platforms.
4. **Layer-shell overlay**
   * Cons: GNOME does not offer layer-shell; separate, larger work.

## Decision Outcome

Chosen option 2.
- API: an array of items `{rect, optional title, optional descr}`; `hide` clears all. D-Bus: `Show(a((iiii)ss))` (empty string means none), `Hide()`, and `SetStyle(ssiss)` because the style lives in the settings on the client side. The extension has no timer; the backend hides after the duration and a newer call cancels the older timer.
- Settings `[highlight]`: border, fill, label text and label background colours (empty means the brand colour from `hf-brand`), border thickness, default duration.
- Threads (Linux): `hf_gui::run` is called on the main thread. egui/eframe runs there; GTK (`gtk::init`, the tray, `gtk::main`) runs on a spawned thread. Tray entries (Quit, Settings, About, Highlight test) send a message over a channel and call `ctx.request_repaint()`; the egui frame handles the message on the main thread. Quit ends `run`. The tray thread reports its own end, also a panic (a drop guard sends a message), and `run` then returns an error that is logged. With no display there is no egui window and the main thread handles the messages itself. The tokio runtime of the server is multi-threaded and its workers are not the main thread, so the server keeps serving while egui owns the main thread. Headless (`gui.enabled = false`, no launcher, or no display) never starts eframe. Status, Settings and About are egui viewports of this one loop (`windows.rs`): one window of each kind at a time, a second request focuses it, closing a window ends only it (see the dialog rule below). The root window is the hidden overlay window where the overlay works (X11). Where it does not (Wayland) the root is a real, decorated, visible "handsfree status" window with the run log (a bounded ring of the last 500 lines fed by a tracing layer: message, `error` field, level, time, run id; Copy and Clear buttons). This is an experiment: a visible transparent 1x1 root was rejected by a real GNOME 50 compositor (wl_surface protocol error 4) and a hidden root is never redrawn on Wayland, so the question is whether a real window is accepted. Wayland lets a client minimize itself but never restore itself, so the status window is visible at start (and no About window starts minimized there), and a close request on it is cancelled and turned into a minimize, because ending the loop would kill every dialog; the Status entry then only focuses it and requests attention, best effort, and may show nothing. If the egui window cannot start or ends, an ERROR with the reason is logged, the tray and the server keep running, and each dialog entry logs a WARN that dialogs are unavailable. The tray menu is Status, Settings…, separator, run controls and Highlight test, separator, Help, Quit, About. `handsfree test settings` and `handsfree test about` exist for testing the windows without the tray; the tray never uses them (the old top-level `settings` and `about` commands were removed). Other platforms keep a stub that reports "unsupported" until the tray is ported.
- The egui window is never destroyed (a winit event loop cannot be created twice per process); it is hidden when idle, with no polling timer: callers wake it with `request_repaint`, and a shown scene schedules a repaint at its deadline. Wayland and XWayland are unsupported.

### Dialog rule (status: decided by the owner)

Dialogs (Settings, About, Status) always run in the handsfree process, as viewports of the one egui loop. There is no fallback that starts another process for a dialog; if the window cannot be shown it is logged and dialogs are unavailable.

Rejected option: a child process per window (the former `ProcessHost`, which started the standalone settings and about commands from the tray, also as an automatic fallback when the egui window failed). Why it was rejected: the app must be one process with one window system connection and one source of state (the run log, the settings it edits and the live status exist only in this process); a second process per dialog splits that, hides failures behind a different program, and was never approved by the owner. The old reason for it (a winit event loop cannot be created twice in a process) is handled by viewports of the one loop. The standalone windows stay only as the test commands `handsfree test settings` and `handsfree test about`, which exist for testing the windows without the tray and are not a way to run the app's dialogs.

## Consequences

* Pros: one call for many items; labels; restyling without a rebuild; the zbus path is covered by tests with a private bus.
* Cons: the extension and the egui window were not run on a real desktop when this was written; the egui overlay is reachable only from the tray process; D-Bus calls block for up to 2 seconds; positions are logical points, so scaled displays need conversion by the caller.

## Confirmation

The owner runs `handsfree doctor`, logs in again, and `handsfree highlight 100 100 300 200 --title Test --descr "Hello"` on GNOME, and the tray's "Highlight test" on both (the tray runs a callback installed by handsfree that goes through `Overlay`, so it uses the extension on GNOME and the egui window on X11; hf-gui cannot depend on handsfree).
