//! Steps every driver can offer, whatever the platform: calling a model and talking to the
//! human. Empty for now: they only have their parameters.

mod steps_act;
mod steps_read;

pub use steps_act::{user_confirm, user_notify};
pub use steps_read::{call_jev, call_llm};
