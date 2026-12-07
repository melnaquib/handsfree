//! [`CelSeqEngine`]: what runs a sequence plan whose conditions are CEL. Empty for now.

/// The engine of one run of a sequence plan with CEL conditions. A driver makes one per run in
/// [`crate::Driver::init_run`] and keeps it by run id. It has no state and no methods yet.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CelSeqEngine {}
