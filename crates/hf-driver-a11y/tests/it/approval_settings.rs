//! The approval settings of the host reach the a11y driver: its `sequence_approval()` is the
//! configured mode, a call may only tighten it, and the timeout is readable.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::time::Duration;

use hf_driver::{ApprovalMode, Driver};
use hf_driver_a11y::A11yDriver;

#[test]
fn a_driver_built_without_settings_keeps_the_defaults() {
    let d = A11yDriver::default();
    assert_eq!(d.sequence_approval(), ApprovalMode::AtStart);
    assert_eq!(d.approval_mode(), ApprovalMode::AtStart);
    assert_eq!(d.approval_timeout(), Duration::from_secs(120));
}

#[test]
fn with_approval_sets_the_mode_and_the_timeout() {
    let d = A11yDriver::with_approval(ApprovalMode::PerStep, Duration::from_secs(30));
    assert_eq!(d.sequence_approval(), ApprovalMode::PerStep);
    assert_eq!(d.approval_timeout(), Duration::from_secs(30));
    // A clone is the same driver.
    assert_eq!(d.clone().sequence_approval(), ApprovalMode::PerStep);
}

#[test]
fn a_call_can_only_tighten_the_configured_mode() {
    let d = A11yDriver::with_approval(ApprovalMode::PerStep, Duration::from_secs(5));
    assert_eq!(
        d.sequence_approval().tighten(Some(ApprovalMode::None)),
        ApprovalMode::PerStep
    );
    let d = A11yDriver::with_approval(ApprovalMode::None, Duration::from_secs(5));
    assert_eq!(
        d.sequence_approval()
            .tighten(Some(ApprovalMode::PerStepAct)),
        ApprovalMode::PerStepAct
    );
}
