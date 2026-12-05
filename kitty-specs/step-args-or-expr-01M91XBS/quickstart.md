# Quickstart

Declare a step input (the tag goes above the derives, and the crate depends on `hf-core`):

```rust
#[step_read_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TreeStepInput {
    pub root: Target,
    pub depth: Option<usize>,
}
// run_cxt: Option<RunContext> is added by the tag.
```

Check it:

1. `cargo test -p hf-core -p hf-driver-macros -p hf-driver-a11y`
2. The tool schema of `a11y_tree` lists `["root", "depth", "run_cxt"]`.
3. A call with `run_cxt.args_overrides` runs the step with `depth` as sent.
