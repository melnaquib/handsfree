//! [`CelSeqEngine`]: what evaluates the CEL conditions of a sequence plan's run, with the `cel`
//! crate (ADR 0002).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use cel::{Context, Env, Program};
use hf_core::Expr;
use serde_json::Value;

use crate::StepError;

/// The results of the steps done so far by step id: what a condition reads as `steps[step_id]`.
pub type VarMap = serde_json::Map<String, Value>;

/// The scheme of the expressions this engine evaluates.
pub const CEL_SCHEME: &str = "cel";

/// The longest expression body, in bytes. A model writes these, so they are capped (ADR 0002).
pub const MAX_EXPR_LEN: usize = 4096;

/// What the engine holds for the variables: the shared map as the run has it, and the same
/// converted to CEL once, so an evaluation copies nothing.
#[derive(Debug, Default)]
struct Vars {
    results: Arc<VarMap>,
    steps: Option<cel::Value>,
}

/// The engine of one run of a sequence plan with CEL conditions. A driver makes one per run in
/// [`crate::Driver::init_run`] and keeps it by run id.
///
/// It holds the variables the conditions read. [`CelSeqEngine::set_vars`] replaces them (it takes
/// the write lock and converts the map to CEL, the one blocking call) and [`CelSeqEngine::eval`]
/// only reads them, so evaluations do not wait for each other. The one variable is `steps`, a map
/// from step id to the step's result: `steps['3.1']`. A step that is not done is not in it, and
/// reading it is an evaluation error. Parsed programs are kept by their text.
pub struct CelSeqEngine {
    env: Arc<Env>,
    vars: RwLock<Vars>,
    programs: Mutex<HashMap<String, Arc<Program>>>,
}

impl std::fmt::Debug for CelSeqEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CelSeqEngine").finish_non_exhaustive()
    }
}

impl Default for CelSeqEngine {
    fn default() -> Self {
        Self {
            env: Arc::new(Env::stdlib()),
            vars: RwLock::default(),
            programs: Mutex::default(),
        }
    }
}

/// A JSON value as CEL: an integer is an `int` when it fits (CEL does not add an `int` to a
/// `uint`, and JSON has one kind of integer), else a `uint`.
fn to_cel(value: &Value) -> cel::Value {
    match value {
        Value::Null => cel::Value::Null,
        Value::Bool(b) => cel::Value::Bool(*b),
        Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => cel::Value::Int(i),
            (None, Some(u)) => cel::Value::UInt(u),
            _ => cel::Value::Float(n.as_f64().unwrap_or(f64::NAN)),
        },
        Value::String(s) => cel::Value::String(Arc::new(s.clone())),
        Value::Array(items) => cel::Value::List(Arc::new(items.iter().map(to_cel).collect())),
        Value::Object(map) => to_cel_map(map),
    }
}

fn to_cel_map(map: &VarMap) -> cel::Value {
    cel::Value::from(
        map.iter()
            .map(|(k, v)| (k.clone(), to_cel(v)))
            .collect::<HashMap<String, cel::Value>>(),
    )
}

impl CelSeqEngine {
    /// Replaces the variables, normally with [`crate::Run::results`]. Blocks while an evaluation
    /// reads them.
    pub fn set_vars(&self, results: Arc<VarMap>) {
        let steps = Some(to_cel_map(&results));
        *self.vars.write().unwrap_or_else(PoisonError::into_inner) = Vars { results, steps };
    }

    /// The variables the next evaluation reads.
    #[must_use]
    pub fn vars(&self) -> Arc<VarMap> {
        Arc::clone(
            &self
                .vars
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .results,
        )
    }

    /// Evaluates `expr` over the variables and gives its value as JSON. Any CEL value: a condition
    /// is a bool, which the caller checks.
    ///
    /// # Errors
    /// `BadArgs` if `expr` is not CEL, is too long or does not parse; `Failed` if evaluating it
    /// fails (reading a step that is not done, a type mismatch) or its value has no JSON form.
    pub fn eval(&self, expr: &Expr) -> Result<Value, StepError> {
        if expr.scheme != CEL_SCHEME {
            return Err(StepError::BadArgs(format!(
                "expression scheme `{}` is not `{CEL_SCHEME}`",
                expr.scheme
            )));
        }
        let program = self.program(&expr.body)?;
        let mut context = Context::with_env(Arc::clone(&self.env));
        let steps = self
            .vars
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .steps
            .clone();
        if let Some(steps) = steps {
            context.add_variable_from_value("steps", steps);
        }
        let value = program.execute(&context).map_err(|e| {
            StepError::failed(std::io::Error::other(format!("`{}`: {e}", expr.body)))
        })?;
        value
            .json()
            .map_err(|e| StepError::failed(std::io::Error::other(e.to_string())))
    }

    /// The program of `body`, parsed once.
    fn program(&self, body: &str) -> Result<Arc<Program>, StepError> {
        if body.len() > MAX_EXPR_LEN {
            return Err(StepError::BadArgs(format!(
                "expression is {} bytes, more than {MAX_EXPR_LEN}",
                body.len()
            )));
        }
        if let Some(p) = self
            .programs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(body)
        {
            return Ok(Arc::clone(p));
        }
        let program = Arc::new(
            self.env
                .compile(body)
                .map_err(|e| StepError::BadArgs(format!("`{body}`: {e}")))?,
        );
        self.programs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(body.to_string(), Arc::clone(&program));
        Ok(program)
    }
}

#[cfg(test)]
#[path = "cel_seq_engine_tests.rs"]
mod tests;
