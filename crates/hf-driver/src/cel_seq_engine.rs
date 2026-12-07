//! [`CelSeqEngine`]: what evaluates the CEL conditions of a sequence plan's run.

use hf_core::Expr;

use crate::StepError;

/// The variables a condition reads: the results of the steps done so far by step id (CEL's
/// `steps['3.1']`), and whatever the driver adds later.
pub type VarMap = serde_json::Map<String, serde_json::Value>;

/// The engine of one run of a sequence plan with CEL conditions. A driver makes one per run in
/// [`crate::Driver::init_run`] and keeps it by run id. It has no state yet.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CelSeqEngine {}

impl CelSeqEngine {
    /// Evaluates a condition (an `Expr` of kind `bool`) over the variables `vars`. Always true for
    /// now: conditions are not evaluated yet.
    ///
    /// # Errors
    /// None for now; the expression will not parse or not give a bool.
    #[allow(clippy::unused_self, clippy::unnecessary_wraps)]
    pub fn eval(&self, expr: &Expr, vars: &VarMap) -> Result<bool, StepError> {
        let _ = (expr, vars);
        Ok(true)
    }
}
