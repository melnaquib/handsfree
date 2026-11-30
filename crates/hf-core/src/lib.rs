//! Plain types shared by the handsfree crates. No policy, no runtime, no evaluation: a crate that
//! needs to run something (CEL, an xa11y selector) depends on this one, never the other way round.

mod expr;

pub use expr::Expr;
