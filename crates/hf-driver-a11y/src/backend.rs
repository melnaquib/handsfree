//! The platform-neutral read trait. One backend per platform; handles are opaque strings.

use std::collections::BTreeMap;

use crate::error::A11yError;
use crate::model::Bounds;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawWindow {
    pub handle: String,
    pub title: String,
    pub app: String,
    pub pid: Option<u32>,
    pub bounds: Option<Bounds>,
    pub focused: bool,
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawNode {
    pub role: String,
    pub name: String,
    pub value: Option<String>,
    /// Names of the states that are on (`focused`, `enabled`, `selected`, ...).
    pub states: Vec<String>,
    /// Other selector attributes the backend can report, by xa11y name and string value:
    /// `checked`, `row`, `column`, `index`, `heading_level`, `url`, `web_role`, ...
    pub attrs: BTreeMap<String, String>,
    pub actions: Vec<String>,
    pub bounds: Option<Bounds>,
    pub text: Option<String>,
    /// Child handles in document order.
    pub children: Vec<String>,
    /// Value and text must never be returned.
    pub password: bool,
}

/// Read-only access to the accessibility tree. There is deliberately no mutating method.
pub trait A11yBackend: Send + Sync {
    fn windows(&self) -> Result<Vec<RawWindow>, A11yError>;
    /// Handles of the top-level nodes of a window.
    fn window_roots(&self, window: &str) -> Result<Vec<String>, A11yError>;
    fn node(&self, handle: &str) -> Result<RawNode, A11yError>;
}
