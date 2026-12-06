//! [`Expr`]: a reference to something a plan names: an id, a selector or an expression.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What `body` is and who resolves it is told by `scheme` and `kind`.
///
/// `scheme` says who reads `body`. Today: `xa11y_stable_id` and `xa11y_selector` look an element
/// up; `cel` computes a value.
///
/// `kind` is a free `String` saying what comes out. Documented values: `element`, `window`,
/// `string`, `bool`, `json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Expr {
    pub scheme: String,
    pub kind: String,
    pub body: String,
}

#[cfg(test)]
#[path = "expr_tests.rs"]
mod tests;
