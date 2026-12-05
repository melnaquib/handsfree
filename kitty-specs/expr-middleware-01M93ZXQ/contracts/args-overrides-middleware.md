# Contract: the args_overrides middleware

Input: a tool call's `args` JSON. Output: the same JSON with overridden arguments replaced, or an invalid-params error.

1. `args.run_cxt` missing, null or not an object: unchanged, done.
2. `run_cxt.args_overrides` missing, null or empty: unchanged, done.
3. Parse it as a map of `Expr` (`deny_unknown_fields`); failure is an error with the serde message.
4. Every key must be a property of the tool's input schema and not `run_cxt`; else an error naming the key and listing the valid arguments.
5. For each key in order: look up the evaluator of `scheme` (none: error naming the scheme), evaluate, check the value against `kind`.
6. Only if all succeeded: set `args[key] = value` for every key. `run_cxt` stays as it came.

Errors are invalid-params and say argument, scheme and kind. The step does not run on error. Priority 60: after `CoordMiddleware` (50).
