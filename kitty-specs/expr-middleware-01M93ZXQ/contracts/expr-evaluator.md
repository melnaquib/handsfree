# Contract: ExprEvaluator and ExprRegistry

```rust
#[async_trait]
pub trait ExprEvaluator: Send + Sync {
    async fn evaluate(&self, expr: &Expr) -> Result<serde_json::Value, EvalError>;
}
```

- One evaluator per scheme in a registry. `register` of a taken scheme fails.
- An evaluator never acts on the desktop. It computes a value.
- The value must fit `expr.kind` (see data-model). The middleware checks it; an evaluator that does not support a kind returns `EvalError::UnsupportedKind`.
- Schemes shipped by this mission: `xa11y_selector`, `xa11y_stable_id` (kind `element`). Not shipped: `cel`, `xa11y_app`, `xa11y_pid`.
