# Tech stack

## Target runtime env

1. Linux Wayland
2. Mac, Windows
3. vt 100
4. browser
5. islotation tech, app armour, selinux, ...
6. Not planned yet;
   * lixnux desktops, kde, gnome,...
   * qt app, gtk,...
   * graphics app;
   * console emulators
   * games
   * lvgl
   * embedded
   * mobile
   * ...

- X11 is **not a hard requirement**: best effort only, never a blocker for v1.

## Naming

See [naming.md](../naming.md).

## Platform APIs

Prefer one maintained cross-platform crate. If none covers a needed capability on every target, write our own crate that wraps the per-platform APIs behind one platform-neutral trait, with one backend per platform (Linux, Mac, Windows) selected by `cfg`. Drivers and the step engine depend only on that trait, never on a platform API directly. Platform-specific code and `unsafe` stay inside the backend. A backend a platform lacks reports "unsupported" instead of failing silently. A new wrapper crate needs the owner's approval ([CONTRIBUTING](../../CONTRIBUTING.md) rule 8), and the choice between existing crates and a wrapper gets an ADR.

## Tech

Library first: a row's example link is where the code starts and whose shape it keeps. Any difference from it is written in the row. See [GUI principles](gui.md).

| Area           | Choice                                     | Why / ADR                              |
| -------------- | ------------------------------------------ | -------------------------------------- |
| Language       | Rust                                       |                                        |
| MCP server     | [pmcp](https://github.com/paiml/rust-mcp-sdk) | [pmcp ref](pmcp-ref/README.md) |
| MCP Protocol   | stdio and / or http                        |                                        |
| Tool schemas   | schemars                                   | typed tool schemas                     |
| Expressions    | CEL, [`cel`](https://crates.io/crates/cel) 0.15.0 (exact pin, `json` feature; [GitHub](https://github.com/cel-rust/cel-rust), [spec](https://github.com/google/cel-spec)) | [0002](adr/0002-cel.md) |
| Expressions    | starlak; deferred                          | [0002](adr/0002-cel.md)                |
| Driver RPC     | JSON-RPC 2.0, NDJSON                       | [0003](adr/0003-driver-rpc.md)         |
| GUI            | egui, eframe ([examples](https://github.com/emilk/egui/tree/main/examples)) | [GUI principles](gui.md) |
| GUI widgets    | [egui-elegance](https://github.com/matrix-research-inc/egui-elegance) 0.21 (its `examples/widgets.rs`) | [gui-theming](gui-theming.md) |
| System tray    | tray-icon ([egui example](https://github.com/tauri-apps/tray-icon/blob/dev/examples/egui.rs)) | GTK thread on Linux, as in the example |
| Message and file dialogs | [rfd](https://github.com/PolyMeilex/rfd) (native Yes/No, OK/Cancel boxes and open/save file dialogs; xdg-portal) | `hf_gui::ask`, `confirm`, `pick_file`, `pick_files`, `save_file`; no text input |
| GUI testing    | egui_kittest (kittest, AccessKit)          |                                        |
| Screen capture | gstreamer-rs, plugins added as needed      | video, KVM capture                     |
| Linux a11y     | xa11y (exact pin)                          | other a11y crates only if needed       |
| Input          | [enigo](https://crates.io/crates/enigo) (keyboard, mouse; Linux, Mac, Windows) | input injection |
| Clipboard      | [arboard](https://crates.io/crates/arboard) 3 (text, `wayland-data-control`) | clipboard steps in the a11y driver; GNOME on Wayland has no data-control |
| Open files/URLs | [opener](https://crates.io/crates/opener) (system default program) | launch via desktop services |
| Standard dirs  | [directories](https://crates.io/crates/directories) (config, cache, data paths) | per-platform locations |
| Config         | [confy](https://crates.io/crates/confy) only (figment parked) |        |
| Proc-macros    | [rsmack](https://rsmack.vercel.app/) (parked; [GitHub](https://github.com/elcoosp/rsmack)) | factory for attribute macros; an alternative to the hand-written `hf-driver-macros` (darling): [step macros](../drivers/step-macros.md). License and version unchecked; needs Rust 1.94+ |
| Registration   | [linkme](https://github.com/dtolnay/linkme) (distributed slices) | drivers register at link time; nothing runs before `main` (`inventory` runs a constructor per entry at load) |
| Async traits   | [async-trait](https://crates.io/crates/async-trait) | pmcp's `ToolMiddleware` is an async trait: `CoordMiddleware` implements it |
| Streams        | [async-stream](https://crates.io/crates/async-stream) (`stream!`) with `futures-core` `Stream`; [tokio-stream](https://crates.io/crates/tokio-stream) for adapters (tests, later broadcast channels) | `step_turns` yields the steps whose turn is next as a run goes on; a plain `Stream`, no unstable `gen` blocks |
| CLI            | clap                                       |                                        |
| Errors         | thiserror 2 (libraries), anyhow (binaries) | charter                                |
| MCP testing    | mcp-tester, cargo-pmcp scenarios           | [pmcp ref](pmcp-ref/README.md) |
| Toolchain      | `rust-toolchain.toml` + `rust-version`     | pinned to stable 1.100.0                |
| Security       | permissions                  | [security/](security/README.md)        |
| Dev Process    | Spec Kitty                                 | `kitty-specs/`                         |
|                |                                            |                                        |
