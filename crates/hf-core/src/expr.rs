//! [`Expr`]: a reference to something a plan names: an id, a selector or an expression.

use std::convert::Infallible;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// What `body` is and who resolves it is told by `scheme` (`xa11y_stable_id`, `xa11y_selector`,
/// `cel`...). A member left out (`None`) takes its default; only `body` is always given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expr {
    /// Who resolves `body`. `None` = the driver's default scheme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
    /// What it resolves to (`element`, `window`, `string`...). `None` = the type of the parameter
    /// it is given for.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub res_type: Option<String>,
    /// The text: an id, a selector, an expression.
    pub body: String,
}

impl Expr {
    /// An `Expr` with only its body; every other member takes its default.
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            scheme: None,
            res_type: None,
            body: body.into(),
        }
    }
}

/// A target given as text is an `Expr` with only its body.
impl FromStr for Expr {
    type Err = Infallible;

    fn from_str(body: &str) -> Result<Self, Infallible> {
        Ok(Self::new(body))
    }
}

#[cfg(test)]
#[path = "expr_tests.rs"]
mod tests;
