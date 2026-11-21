//! Node info by id on xa11y's in-memory mock provider. Ids of nodes come from listings (search and
//! tree tests); here: error cases and the shared shaping.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_driver_a11y::{A11yDriver, A11yError, Fields, NodeId};

fn driver() -> A11yDriver {
    A11yDriver::new(xa11y::mock::build_provider())
}

#[test]
fn unknown_node_id_is_an_error() {
    let d = driver();
    let g = d.generation();
    let r = d.node_infos(&[NodeId::new(g, "n999")], &Fields::compact(), false);
    assert!(matches!(r[0], Err(A11yError::UnknownId(_))));
}

#[test]
fn stale_node_id_is_an_error() {
    let d = driver();
    let old = d.generation();
    let _ = d.list_windows().unwrap();
    let r = d.node_infos(&[NodeId::new(old, "n1")], &Fields::compact(), true);
    assert!(matches!(r[0], Err(A11yError::StaleId { .. })));
}

#[test]
fn one_result_per_id() {
    let d = driver();
    let g = d.generation();
    let ids = [NodeId::new(g, "n1"), NodeId::new(g, "n2")];
    assert_eq!(d.node_infos(&ids, &Fields::compact(), false).len(), 2);
}
