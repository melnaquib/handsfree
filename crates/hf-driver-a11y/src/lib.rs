//! Accessibility driver, read side.
//!
//! A thin layer over xa11y: xa11y parses and matches selectors and captures trees;
//! [`A11yDriver`] issues typed ids, applies limits, shapes results and redacts passwords.
//! Reads never change desktop state.

pub mod driver;
pub mod error;
pub mod id;
pub mod limits;
pub mod model;
pub mod query;
pub mod search;
pub mod shape;
pub mod tree;

pub use driver::A11yDriver;
pub use error::A11yError;
pub use id::{NodeId, WindowId};
pub use limits::{Caps, Limits};
pub use model::{Bounds, Field, Fields, NodeInfo, WindowInfo};
pub use query::{Query, QueryError};
pub use search::ListResult;
