//! [`OrExpr`]: a step parameter given either as its value or as an [`Expr`] to evaluate.

use std::str::FromStr;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::Expr;

/// In JSON it is the plain value, or an object `{scheme, kind, body}`. The value is tried first
/// when reading.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum OrExpr<T: FromStr> {
    Val(T),
    Expr(Expr),
}

#[cfg(test)]
#[path = "or_expr_tests.rs"]
mod tests;
