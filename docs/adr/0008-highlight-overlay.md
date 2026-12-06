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
2. **`zbus` client for GNOME and one persistent egui window in the tray (chosen)**
   * Pros: typed D-Bus calls with a timeout, tested against a real daemon; the egui window is created once; one `Overlay` entry point for both.
   * Cons: a direct `zbus` dependency (approved by the owner; already in the lock) and a direct `winit` dependency (already in the lock) to run the egui event loop off the main thread, which the GTK tray holds.
3. **egui on the main thread and GTK in a thread**
   * Pros: no `winit` dependency.
   * Cons: changes the tray and Quit handling; the overlay would then also exist where it cannot work.
4. **Layer-shell overlay**
   * Cons: GNOME does not offer layer-shell; separate, larger work.

## Decision Outcome

Chosen option 2.
- API: an array of items `{rect, optional title, optional descr}`; `hide` clears all. D-Bus: `Show(a((iiii)ss))` (empty string means none), `Hide()`, and `SetStyle(ssiss)` because the style lives in the settings on the client side. The extension has no timer; the backend hides after the duration and a newer call cancels the older timer.
- Settings `[highlight]`: border, fill, label text and label background colours (empty means the brand colour from `hf-brand`), border thickness, default duration.
- The egui window is never destroyed (a winit event loop cannot be created twice per process); it is hidden when idle. Wayland and XWayland are unsupported.

## Consequences

* Pros: one call for many items; labels; restyling without a rebuild; the zbus path is covered by tests with a private bus.
* Cons: the extension and the egui window were not run on a real desktop when this was written; the egui overlay is reachable only from the tray process; D-Bus calls block for up to 2 seconds; positions are logical points, so scaled displays need conversion by the caller.

## Confirmation

The owner runs `handsfree doctor`, logs in again, and `handsfree highlight 100 100 300 200 --title Test --descr "Hello"` on GNOME, and the tray's "Highlight test" on X11.
