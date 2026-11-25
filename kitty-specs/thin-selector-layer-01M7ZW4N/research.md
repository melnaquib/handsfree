# Research: Thin selector layer over xa11y

Verified in `~/.cargo/registry/src/*/xa11y-core-0.16.1` and `xa11y-0.16.1`.

| ID | Decision | Rationale | Alternatives |
|---|---|---|---|
| R1 | Drop our `A11yBackend` trait; the driver holds `Arc<dyn xa11y::Provider>`. | xa11y is the maintained cross-platform crate (tech stack "Platform APIs" paragraph); its `Provider` trait is already the platform-neutral seam, with a real and a mock implementation. | Keep our trait and a fake backend: duplicates xa11y and drifted from it. |
| R2 | Searches use `Locator::new(provider, root, selector).elements()`; `root` is `None` for desktop-wide or a window's `ElementData`. | It parses with `SelectorGroup::parse`, applies provider fast paths, per-segment `:nth`, dedup and document order, and returns xa11y errors. | `provider.find_elements_group` per app: allows limit pushdown but repeats the rootless app enumeration `Locator` already does. Deferred (R6). |
| R3 | Trees use `Element::capture(CaptureOptions::new().max_depth(d).max_nodes(n).text(..))`. | It is xa11y's bounded pre-order capture with `Truncation` flags and `children_truncated` per node. | Own walk over `Element::children()`: more code, no benefit. |
| R4 | Node info is built from the `ElementData` captured when the id was issued; `Element::check_alive()` confirms the element still exists. | Thin; stale elements are reported, not guessed. | Re-read each node live: xa11y exposes no refresh call. |
| R5 | `text` is only a returned field (from capture text detail, redacted for passwords); no selector attribute. | Owner decision; xa11y has no `text` attribute (unknown names read raw platform data and match nothing). | Keep `text` as an extra attribute: rejected, breaks portability. |
| R6 | No limit pushdown now. | `Locator::elements` returns the full match list; caps truncate it. Simple, correct. | Pushdown through `find_elements_group(.., limit, ..)`: later if a search is too slow. |
| R7 | Windows are xa11y's `Window`/`Dialog` elements from `App::windows`; `window` is an ordinary role in selectors. | Our own `window` pseudo-node is no longer needed. | Keep pseudo-node: unneeded. |
| R8 | The mock provider is `xa11y::mock::build_provider()` (feature `test-support`, doc-hidden, "for binding tests"). Use it as a dev-dependency feature only. | Gives a display-free tree in the gate. | Our own provider implementation: the trait is large. |

Dependency check (supply chain): xa11y `=0.16.1` is already an exact pin and in the tech stack; making it non-optional pulls the Linux backend (`xa11y-linux`, AT-SPI over D-Bus) into normal builds. `cargo build` was verified to work on this machine in the previous mission. No lifecycle scripts are involved.
