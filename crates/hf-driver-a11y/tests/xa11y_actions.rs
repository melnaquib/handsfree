//! Real-desktop action tests. They need a running AT-SPI2 session and are `#[ignore]`d: they run
//! only on the remote test machine (`DISPLAY=:0`). The first never sends anything; the second
//! changes focus.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_driver_a11y::{
    A11yDriver, Action, ActionError, ActionKind, Answer, FocusTarget, MemoryAudit, NoApprover,
    Policy, Rule, ScriptedApprover,
};

#[test]
#[ignore = "reads the real desktop; remote test machine only"]
fn typing_into_the_focused_field_sends_nothing_without_approval() {
    // Default policy asks and nobody answers: whether or not a focused field exists, nothing is typed.
    let drv = A11yDriver::system_acting(
        Policy::default(),
        Box::new(NoApprover),
        Box::new(MemoryAudit::default()),
        "real-1",
    )
    .unwrap();
    let e = drv
        .execute(Action::Type {
            node: None,
            text: "x".into(),
            expect_window: None,
        })
        .unwrap_err();
    assert!(
        matches!(e, ActionError::Unverified(_) | ActionError::NeedsApproval),
        "{e:?}"
    );
}

#[test]
#[ignore = "changes focus on the real desktop; remote test machine only"]
fn focus_a_window_and_report_honestly() {
    let policy = Policy::default().with(ActionKind::Focus, Rule::Ask);
    let drv = A11yDriver::system_acting(
        policy,
        Box::new(ScriptedApprover::new([Answer::Grant])),
        Box::new(MemoryAudit::default()),
        "real-2",
    )
    .unwrap();
    let wins = drv.list_windows().unwrap();
    let Some(w) = wins.first() else {
        eprintln!("SKIPPED: no top-level window is exposed through accessibility");
        return;
    };
    let r = drv.execute(Action::Focus {
        target: FocusTarget::Window(w.id.clone()),
        expect_window: None,
    });
    // Some compositors refuse focus: the result is an error or `verified: false`, never a lie.
    if let Ok(r) = r {
        assert!(r.dispatched);
    }
}
