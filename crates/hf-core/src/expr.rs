//! [`Expr`]: a reference to something a plan names: an id, a selector or an expression.

use schemars::JsonSchema;
use serde::Deserialize;

/// What `body` is and who resolves it is told by `scheme` (`xa11y_stable_id`, `xa11y_selector`,
/// `cel`...) and `kind` (`element`, `window`, `string`...).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Expr {
    pub scheme: String,
    pub kind: String,
    pub body: String,
}

#[cfg(test)]
#[path = "expr_tests.rs"]
mod tests;
