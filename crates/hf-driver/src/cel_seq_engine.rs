//! [`CelSeqEngine`]: what evaluates the CEL conditions of a sequence plan's run.

use std::sync::{Arc, PoisonError, RwLock};

use hf_core::Expr;
use serde_json::Value;

use crate::StepError;

/// The results of the steps done so far by step id: what a condition reads as `steps[step_id]`.
pub type VarMap = serde_json::Map<String, Value>;

/// The engine of one run of a sequence plan with CEL conditions. A driver makes one per run in
/// [`crate::Driver::init_run`] and keeps it by run id.
///
/// It holds the variables the conditions read. [`CelSeqEngine::set_vars`] replaces them (it takes
/// the write lock, the one blocking call) and [`CelSeqEngine::eval`] only reads them, so
/// evaluations do not wait for each other. The map is shared, never copied: a step that is not
/// done is missing from it, and `steps[step_id]` for it is an evaluation error.
#[derive(Debug, Default)]
pub struct CelSeqEngine {
    vars: RwLock<Arc<VarMap>>,
}

impl CelSeqEngine {
    /// Replaces the variables, normally with [`crate::Run::results`]. Blocks while an evaluation
    /// reads them.
    pub fn set_vars(&self, results: Arc<VarMap>) {
        *self.vars.write().unwrap_or_else(PoisonError::into_inner) = results;
    }

    /// The variables the next evaluation reads.
    #[must_use]
    pub fn vars(&self) -> Arc<VarMap> {
        Arc::clone(&self.vars.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Evaluates `expr` over the variables and gives its value as JSON. Always `true` for now:
    /// conditions are not evaluated yet.
    ///
    /// # Errors
    /// None for now; the expression will not parse or will fail (an unknown `steps[step_id]`).
    #[allow(clippy::unnecessary_wraps)]
    pub fn eval(&self, expr: &Expr) -> Result<Value, StepError> {
        let _ = (expr, self.vars());
        Ok(Value::Bool(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr() -> Expr {
        Expr {
            scheme: "cel".into(),
            kind: "bool".into(),
            body: "true".into(),
        }
    }

    #[test]
    fn eval_gives_json_and_is_true_for_now() {
        assert_eq!(
            CelSeqEngine::default().eval(&expr()).unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn set_vars_shares_the_map_it_is_given() {
        let engine = CelSeqEngine::default();
        assert!(engine.vars().is_empty());
        let mut map = VarMap::new();
        map.insert("1".into(), Value::from(1));
        let map = Arc::new(map);
        engine.set_vars(Arc::clone(&map));
        assert!(Arc::ptr_eq(&engine.vars(), &map));
    }
}
