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

## Tech


| Area           | Choice                                     | Why / ADR                              |
| -------------- | ------------------------------------------ | -------------------------------------- |
| Language       | Rust                                       |                                        |
| MCP server     | [pmcp](https://github.com/paiml/rust-mcp-sdk) | [pmcp ref](tech/pmcp-ref/README.md) |
| MCP Protocol   | stdio and / or http                        |                                        |
| Tool schemas   | schemars                                   | typed tool schemas                     |
| Expressions    | CEL,`cel` 0.15.0 (exact pin)               | [0002](adr/0002-cel.md)                |
| Expressions    | starlak; deferred                          | [0002](adr/0002-cel.md)                |
| Driver RPC     | JSON-RPC 2.0, NDJSON                       | [0003](adr/0003-driver-rpc.md)         |
| GUI            | egui, eframe                               |                                        |
| GUI widgets    | [egui-elegance](https://github.com/matrix-research-inc/egui-elegance) | [gui-theming](tech/gui-theming.md) |
| System tray    | tray-icon (egui example)                   |                                        |
| GUI testing    | egui_kittest (kittest, AccessKit)          |                                        |
| Screen capture | gstreamer-rs, plugins added as needed      | video, KVM capture                     |
| Linux a11y     | xa11y (exact pin)                          | other a11y crates only if needed       |
| Config         | [confy](https://crates.io/crates/confy) only (figment parked) |        |
| CLI            | clap                                       |                                        |
| Errors         | thiserror 2 (libraries), anyhow (binaries) | charter                                |
| MCP testing    | mcp-tester, cargo-pmcp scenarios           | [pmcp ref](tech/pmcp-ref/README.md) |
| Toolchain      | `rust-toolchain.toml` + `rust-version`     | pinned to stable 1.99.1                |
| Security       | permissions                  | [security/](security/README.md)        |
| Dev Process    | Spec Kitty                                 | `kitty-specs/`                         |
|                |                                            |                                        |
