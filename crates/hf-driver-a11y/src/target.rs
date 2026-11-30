//! What a step acts on.

use std::convert::Infallible;
use std::str::FromStr;

use hf_core::Expr;
use hf_driver::StepError;
use xa11y::Element;

/// An element itself, or an [`Expr`] that names one. A target that arrives as text (a plan
/// calling a step by name) is an `Expr`; resolving it is for whatever runs the plan.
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

impl FromStr for Target {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Infallible> {
        Ok(Target::Expr(Expr::new(text)))
    }
}
