//! Accessibility driver.
//!
//! A thin layer over xa11y: xa11y parses and matches selectors and captures trees;
//! [`A11yDriver`] issues typed ids, applies limits, shapes results and redacts passwords.
//! Reads never change desktop state. Actions go through one enforcement path
//! ([`A11yDriver::execute`]). One driver does both: its ops are registered with `hf_driver` as
//! read ops and act ops, and `driver_caps` lists them.

pub mod acting;
pub mod action;
pub mod approval_ops;
pub mod approve;
pub mod audit;
pub mod driver;
pub mod error;
pub mod id;
mod launch;
pub mod limits;
pub mod model;
pub mod ops;
pub mod policy;
pub mod query;
pub mod search;
pub mod shape;
pub mod tree;

pub use action::{Action, ActionKind, ActionResult, FocusTarget, Verified};
pub use approve::{Answer, Approver, NoApprover, Request, ScriptedApprover, APPROVAL_TIMEOUT};
pub use audit::{AuditRecord, AuditSink, MemoryAudit, NullAudit, Outcome};
pub use driver::A11yDriver;
pub use error::{A11yError, ActionError};
pub use id::{NodeId, WindowId};
pub use limits::{Caps, Limits};
pub use model::{Bounds, Field, Fields, NodeInfo, WindowInfo};
pub use policy::{Policy, Rule};
pub use query::{Query, QueryError};
pub use search::ListResult;
