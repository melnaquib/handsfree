//! What a step acts on.

use std::borrow::Cow;
use std::str::FromStr;

use hf_core::Expr;
use hf_driver::StepError;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer};
use xa11y::Element;

/// An element itself, or an [`Expr`] that names one. Resolving an `Expr` is for
/// whatever runs the plan.
#[derive(Debug, Clone)]
pub enum Target {
    Element(Box<Element>),
    Expr(Expr),
}

impl Target {
    /// The element to act on.
    ///
    /// # Errors
    /// `Unsupported` for an `Expr`: nothing resolves one yet.
    pub fn element(self) -> Result<Element, StepError> {
        match self {
            Target::Element(element) => Ok(*element),
            Target::Expr(_) => Err(StepError::Unsupported(
                "an expression target (a plan resolves it)",
            )),
        }
    }
}

impl From<Element> for Target {
    fn from(element: Element) -> Self {
        Target::Element(Box::new(element))
    }
}

/// A target given as text is an [`Expr`] written as JSON: `{"scheme": .., "kind": .., "body": ..}`.
impl FromStr for Target {
    type Err = serde_json::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        serde_json::from_str(text).map(Target::Expr)
    }
}

/// A target in a tool call is an [`Expr`]: an element handle cannot come over the wire.
impl<'de> Deserialize<'de> for Target {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Expr::deserialize(deserializer).map(Target::Expr)
    }
}

impl JsonSchema for Target {
    fn schema_name() -> Cow<'static, str> {
        Expr::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        Expr::json_schema(generator)
    }
}
