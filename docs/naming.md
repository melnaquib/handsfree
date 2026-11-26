# Naming

Status: draft.

## Crates and binaries
- Every crate, binary, MCP server name and scenario folder uses the prefix `hf-`, for example `hf-handeye-core`, `hf-handeye-server`, `hf-fsm-driver-a11y`.
- The main crate and its executable are named `handsfree`, the one exception to the prefix.
- Rust identifiers follow from the crate name (`hf_handeye_core`).
- Crate names are lowercase, hyphen-separated, and say what the crate is (`-core`, `-server`, `-driver-<platform>`).

## Rules
- The internal crate name `handeye` appears only in coding contexts (code, `Cargo.toml`, commands). Docs and user-facing text say "handsfree".
- New crates and dependencies need the owner's approval ([CONTRIBUTING](../CONTRIBUTING.md) rule 8).

## Brand
- `brand/brand.toml` and the images in `brand/` are the only source of the app name, tagline, links and icon. Code reads them through the `hf-brand` crate (`BRAND`, `ICON_PNG`); it never copies a name, link or icon.
- The app name and licence come from Cargo (`CARGO_PKG_*`), not from the brand file.
