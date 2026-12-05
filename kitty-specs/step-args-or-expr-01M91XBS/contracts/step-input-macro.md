# Contract: `step_input`

Called by `step_read_input` and `step_act_input`; not meant to be written by hand.

- **Input**: a struct with named fields (possibly none), tagged above its `derive` attributes.
- **Output**: the same struct plus, last, `/// Only set when the step runs as part of a plan.` `pub run_cxt: Option<::hf_core::RunContext>`, and `impl <Struct> { pub const ARG_NAMES: &'static [&'static str] = &[..]; }`.
- **Errors (compile time, naming the struct and the field)**: a field called `run_cxt` already exists; the item is not a struct with named fields (tuple or unit struct, enum).
- **Does not**: wrap or rename any field, read overrides, or touch the output tags.
