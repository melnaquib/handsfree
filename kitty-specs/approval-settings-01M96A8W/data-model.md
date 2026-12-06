# Data Model: Approval timeout and sequence approval settings

## Settings file (TOML, group `[run]`)

| Key | Type | Default | Rule |
|-----|------|---------|------|
| `approval_timeout_secs` | integer | 120 | greater than 0 |
| `sequence_approval` | string | `"at_start"` | one of `none`, `at_start`, `per_step_act`, `per_step` |

## Types

- `hf_config::SequenceApproval { None, AtStart, PerStepAct, PerStep }`, serde `snake_case`, `Default = AtStart`, `Copy`.
- `hf_config::Run::approval_timeout() -> Duration`.
- `hf_driver::ApprovalMode: From<hf_config::SequenceApproval>`.
- `A11yDriver::with_approval(impl Into<ApprovalMode>, Duration) -> A11yDriver`, `A11yDriver::approval_timeout() -> Duration`, `Driver::sequence_approval()` returns the stored mode.
- `handsfree::RunConfig { sequence_approval: SequenceApproval, approval_timeout: Duration, .. }` and `RunConfig::a11y_driver() -> A11yDriver`.
