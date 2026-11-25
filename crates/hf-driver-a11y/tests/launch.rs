//! Launch and open: gated by policy and approval, no shell, literal arguments. Launches run real
//! programs (`true`, `touch`); `open` would start the user's handler, so its test is `#[ignore]`d.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hf_driver_a11y::{
    A11yDriver, Action, ActionError, ActionKind, Answer, Approver, AuditRecord, AuditSink,
    MemoryAudit, NoApprover, Policy, Request, Rule, ScriptedApprover, Verified,
};

struct Sh<T>(Arc<T>);
impl Approver for Sh<ScriptedApprover> {
    fn ask(&self, r: &Request, t: Duration) -> Answer {
        self.0.ask(r, t)
    }
}
impl AuditSink for Sh<MemoryAudit> {
    fn record(&self, r: AuditRecord) {
        self.0.record(r);
    }
}

fn setup(
    policy: Policy,
    answers: Vec<Answer>,
) -> (A11yDriver, Arc<MemoryAudit>, Arc<ScriptedApprover>) {
    let audit = Arc::new(MemoryAudit::default());
    let approver = Arc::new(ScriptedApprover::new(answers));
    let drv = A11yDriver::acting(
        xa11y::mock::build_provider(),
        policy,
        Box::new(Sh(Arc::clone(&approver))),
        Box::new(Sh(Arc::clone(&audit))),
        "run-3",
    );
    (drv, audit, approver)
}

fn launch_action(program: &str, args: &[&str]) -> Action {
    Action::Launch {
        program: program.into(),
        args: args.iter().map(|s| (*s).into()).collect(),
    }
}

/// A path in the temp dir that does not exist yet.
fn fresh_path(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("hf-launch-{}-{name}", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

/// The launched program runs on its own: wait for what it leaves behind.
fn appears(p: &Path) -> bool {
    let end = Instant::now() + Duration::from_secs(3);
    while Instant::now() < end {
        if p.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn default_policy_needs_approval_before_anything_starts() {
    let marker = fresh_path("denied");
    let (drv, _, approver) = setup(Policy::default(), vec![Answer::Deny, Answer::Deny]);
    let touch = launch_action("touch", &[marker.to_str().unwrap()]);
    assert_eq!(drv.execute(touch).unwrap_err(), ActionError::NeedsApproval);
    assert_eq!(
        drv.execute(Action::Open {
            target: "/tmp/a.txt".into()
        })
        .unwrap_err(),
        ActionError::NeedsApproval
    );
    assert_eq!(approver.asked().len(), 2);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!marker.exists(), "the program started without approval");
}

#[test]
fn headless_run_starts_nothing() {
    let marker = fresh_path("headless");
    let drv = A11yDriver::acting(
        xa11y::mock::build_provider(),
        Policy::default().with(ActionKind::Launch, Rule::Ask),
        Box::new(NoApprover),
        Box::new(MemoryAudit::default()),
        "r",
    );
    assert_eq!(
        drv.execute(launch_action("touch", &[marker.to_str().unwrap()]))
            .unwrap_err(),
        ActionError::NeedsApproval
    );
    std::thread::sleep(Duration::from_millis(300));
    assert!(!marker.exists());
}

#[test]
fn granted_launch_names_the_pid_and_passes_literal_arguments() {
    // `touch` makes a file named by its argument: shell syntax in the name must stay literal.
    let marker = fresh_path("a b; $(id)");
    let (drv, audit, _) = setup(Policy::default(), vec![Answer::Grant]);
    let r = drv
        .execute(launch_action("touch", &[marker.to_str().unwrap()]))
        .unwrap();
    assert!(r.dispatched);
    assert!(r.pid.is_some_and(|p| p > 0));
    assert_eq!(r.verified, Verified::Unverifiable);
    assert!(appears(&marker), "no file named literally {marker:?}");
    let _ = std::fs::remove_file(&marker);
    // The audit record names the program, never the arguments.
    let recs = audit.records();
    assert_eq!(recs[0].target.as_deref(), Some("touch"));
    assert!(!format!("{recs:?}").contains("hf-launch"));
}

#[test]
fn the_approval_request_shows_the_arguments() {
    let (drv, _, approver) = setup(Policy::default(), vec![Answer::Grant]);
    drv.execute(launch_action("true", &["-c", "print(1)"]))
        .unwrap();
    let asked = approver.asked();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].message.contains("true"), "{:?}", asked[0]);
    assert!(asked[0].message.contains("print(1)"), "{:?}", asked[0]);
}

#[test]
fn the_approval_shows_each_argument_whole_and_quoted() {
    let (drv, _, approver) = setup(Policy::default(), vec![Answer::Grant]);
    let long = "x".repeat(300);
    drv.execute(launch_action("true", &["a b", "line\nbreak", &long]))
        .unwrap();
    let message = approver.asked()[0].message.clone();
    assert!(message.contains(r#""a b""#), "{message}");
    assert!(message.contains(r#""line\nbreak""#), "{message}");
    assert!(message.contains(&long), "not shortened");
}

#[test]
fn a_launch_too_long_to_show_is_refused_before_asking() {
    let (drv, _, approver) = setup(Policy::default(), vec![Answer::Grant]);
    let e = drv
        .execute(launch_action("true", &[&"x".repeat(5000)]))
        .unwrap_err();
    assert!(matches!(e, ActionError::Refused(_)));
    assert!(approver.asked().is_empty());
}

#[test]
fn allow_rule_skips_the_approver() {
    let policy = Policy::default().with(ActionKind::Launch, Rule::Allow);
    let (drv, _, approver) = setup(policy, vec![]);
    let r = drv.execute(launch_action("true", &[])).unwrap();
    assert!(r.dispatched);
    assert!(approver.asked().is_empty());
}

#[test]
fn bad_names_are_refused_before_asking() {
    let (drv, _, approver) = setup(Policy::default(), vec![Answer::Grant; 4]);
    for a in [
        launch_action("", &[]),
        launch_action("-evil", &[]),
        launch_action("p", &["a\0b"]),
        Action::Open {
            target: "-x".into(),
        },
    ] {
        assert!(matches!(
            drv.execute(a).unwrap_err(),
            ActionError::Refused(_)
        ));
    }
    assert!(approver.asked().is_empty());
}
