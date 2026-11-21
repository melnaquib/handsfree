# Data model: Thin selector layer over xa11y

- **A11yDriver**: `provider: Arc<dyn Provider>`; `state: Mutex<State>`.
- **State**: `generation: u64` (starts at 1), `next: u64`, `elements: HashMap<String, Element>` (handle to element, current generation only).
- **WindowId / NodeId**: `{generation, handle}`, serialised `g<generation>:<handle>` (unchanged). Handles are issued by the driver (`w<n>`, `n<n>`).
- **WindowInfo / NodeInfo / Fields**: unchanged records; `text` is an optional returned field.
- **Limits / Caps**: unchanged; `resolve()` clamps requested depth and nodes to hard caps; the byte cap applies to the serialised result.
- **ListResult**: `{nodes, truncated, clamped, total_seen}` unchanged; `truncated` is set from xa11y's `Truncation::any()` (depth, nodes, text, time) or from a cap.
- **A11yError**: `Unavailable`, `Unsupported`, `UnknownId`, `StaleId{id, generation, current}`, `Selector(String)` (xa11y's message), `Backend(String)`. `SelectorError` (with position) is removed.

Invariants: a new `list_windows` or `list_nodes` bumps the generation and clears the table; an id of an older generation is `StaleId`; a handle not in the table is `UnknownId`; password elements never yield value or text.
