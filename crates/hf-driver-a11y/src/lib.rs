//! Accessibility driver, read side.
//!
//! A platform-neutral trait ([`A11yBackend`]) exposes windows and nodes by opaque handles.
//! [`A11yDriver`] implements the reads on top of it: window and node info, tree listing and
//! desktop-wide search with selectors, bounded by limits, with typed ids and redaction.
//! Reads never change desktop state.

pub mod backend;
pub mod driver;
pub mod error;
pub mod fake;
pub mod filter;
pub mod id;
pub mod limits;
pub mod model;
pub mod selector;
#[cfg(feature = "xa11y")]
pub mod xa11y_backend;

pub use backend::{A11yBackend, RawNode, RawWindow};
pub use driver::{A11yDriver, ListResult};
pub use error::{A11yError, SelectorError};
pub use fake::FakeBackend;
pub use filter::{MatchNode, Matcher, Selector, NO_ATTRS};
pub use id::{NodeId, WindowId};
pub use limits::{Caps, Limits};
pub use model::{Bounds, Field, Fields, NodeInfo, WindowInfo};
pub use selector::parse as parse_selector;
