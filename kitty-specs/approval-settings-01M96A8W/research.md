# Research: Approval timeout and sequence approval settings

- **R1 Ticket drift.** No `Policy` type exists. `ApprovalMode` (`crates/hf-driver/src/sequence.rs`) has `none`, `at_start`, `per_step_act`, `per_step`, serde `snake_case`, default `at_start`, and `tighten`. The driver reads it through `Driver::sequence_approval()` (default `ApprovalMode::default()`).
- **R2 Crate edges.** `hf-driver` depends on `hf-config`; `hf-config` has only serde, confy, directories, thiserror. So the settings enum cannot be `ApprovalMode` without moving it. A mirror enum plus `From` in `hf-driver` is the smallest change.
- **R3 Existing pattern.** `Run.plan_max_time_secs` (u64, default 900, `validate` rejects 0, dialog `DragValue` range 1..=86400, accessor `plan_max_time()`). The new timeout follows it.
- **R4 Host.** The host (`crates/handsfree`) has `RunConfig::from_settings`; drivers are otherwise built by a linkme slice with `Default`. `handsfree` depends on `hf-driver-a11y` but not `hf-driver`, so `with_approval` takes `impl Into<ApprovalMode>` and the host passes `SequenceApproval` directly.
