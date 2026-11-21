# Research: GUI shell

- R1 Dependencies: eframe and egui_kittest are rows in docs/tech-stack/README.md (GUI, GUI testing), so adding them is within the approved stack. egui is used through `eframe::egui`.
- R2 Headless: a scratch crate with eframe 0.37 and egui_kittest 0.37 builds on this machine with no system libraries; kittest's harness does not open a window.
- R3 tray-icon 0.26: fails to build here (`gobject-2.0` / GTK missing). Blocker for the tray backend only; recorded on the ticket.
- R4 Window close means quit: with no tray there is nothing to hide into.
- R5 `gui.enabled`: minimal settings addition so servers without a display, and tests, can skip the GUI.
