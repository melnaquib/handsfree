//! What a step acts on: an xa11y selector.

use std::borrow::Cow;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use hf_driver::StepError;
use schemars::{json_schema, JsonSchema, Schema, SchemaGenerator};
use serde::Deserialize;
use xa11y::{Element, Locator, Provider};

/// An xa11y selector, for example a stable id selector: `[stable_id="btn-back"]`. It must match
/// exactly one element; the step passes it to xa11y.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Target(String);

impl Target {
    /// The one element the selector matches, searched from xa11y's system root (every
    /// application), which is the only root a selector alone can mean. xa11y narrows the search
    /// by the selector's first role, name or id, so no wider walk is made than the selector asks.
    ///
    /// # Errors
    /// `BadTarget` when the selector is malformed, matches nothing, or matches several: an act
    /// is never aimed at the first of many.
    pub fn resolve(&self, provider: &Arc<dyn Provider>) -> Result<Element, StepError> {
        let mut found = Locator::new(Arc::clone(provider), None, &self.0)
            .elements()
            .map_err(|e| StepError::BadTarget(format!("selector {:?}: {e}", self.0)))?;
        match found.len() {
            0 => Err(StepError::BadTarget(format!(
                "selector {:?} matches nothing",
                self.0
            ))),
            1 => Ok(found.remove(0)),
            n => Err(StepError::BadTarget(format!(
                "selector {:?} matches {n} elements; make it match one (a stable id does)",
                self.0
            ))),
        }
    }
}

impl FromStr for Target {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Target(text.to_owned()))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl JsonSchema for Target {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Target")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "xa11y selector, for example a stable id selector: [stable_id=\"btn-back\"]"
        })
    }
}
