# Implementation Plan: Settings with confy

**Branch**: `feat/settings-confy` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/settings-confy-01M7XYM6/spec.md`

Branch contract: current branch `feat/settings-confy`; planning base `feat/settings-confy`; final merge target `feat/settings-confy`; the current branch matches the target.

## Summary

Add a `settings` module to the `handsfree` crate: a typed `Settings` (groups mcp, logs, screenshots, permissions, run, llm, jev) with `Default`, `#[serde(default)]` and `#[serde(deny_unknown_fields)]`, loaded and saved with confy from `<platform config dir>/handsfree/settings.toml` (override: `HANDSFREE_CONFIG`). `validate()` rejects invalid values. `RunConfig` is built from `Settings`; the hard-coded `defaults` module goes away. `main` loads settings after argument parsing and exits 1 with one line naming the file and cause on failure. HTTP stays loopback; there is no bind-address setting.

## Technical Context

**Language/Version**: Rust 1.100.0 (rust-toolchain.toml)
**Primary Dependencies**: `confy` and `directories` (both listed in docs/tech-stack/README.md; new to the workspace, approved by the stack), `serde` (existing workspace dependency, `derive`). confy's default format is TOML; no direct `toml` dependency.
**Storage**: one TOML settings file via confy
**Testing**: unit tests in `settings.rs` with temp files (confy `load_path`/`store_path`); process tests set `HANDSFREE_CONFIG` to a temp path
**Target Platform**: Linux first; paths come from `directories` so Mac and Windows work
**Project Type**: single workspace, existing crate `handsfree`
**Performance Goals**: none
**Constraints**: loopback only; no secrets; no `unwrap`/`expect` in non-test code; tests never touch the user's real file
**Scale/Scope**: about 250 lines plus tests

## Charter Check

| Rule | Status |
|---|---|
| Spec first, tests first | Tasks order tests before code |
| `make quality-gate` | Required per work package |
| No `unwrap`/`expect` outside tests | `SettingsError` values |
| New dependency needs owner | confy and directories are in the owner's tech stack; recorded in research R1 |
| Local only; no secrets | NFR-001, NFR-002 |
| Docs with the change | `docs/help/README.md` settings section |

## Project Structure

```
crates/handsfree/
├── Cargo.toml          # + confy, directories, serde
└── src/
    ├── settings.rs     # Settings, groups, validate, load/save, path
    ├── config.rs       # RunConfig::from_settings
    ├── defaults.rs     # removed
    ├── error.rs        # + StartError::Settings
    └── main.rs         # load settings, exit 1 on failure
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | `Settings` types, defaults, validation | FR-001, FR-003, FR-005, FR-007, NFR-002 | `directories` for folder defaults |
| IC-02 | Load/save with confy, path override, unknown keys | FR-002, FR-004, FR-008, NFR-003 | `deny_unknown_fields`; error names file |
| IC-03 | `RunConfig::from_settings`, `main`, process tests, docs | FR-006, FR-007, NFR-001, SC-001..SC-003 | Replaces `defaults.rs` |

## Risks

- confy writes the default file on first load (a side effect on first run); documented.
- confy error text for unknown fields comes from the TOML deserializer; the test asserts the key name appears.
- Process tests keep the fixed port from the previous mission (known limitation).
