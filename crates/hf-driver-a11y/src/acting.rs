//! The one enforcement path. [`A11yDriver::execute`] is the only way anything mutating runs:
//! validate ids and caps, apply policy, ask the human where needed, act, verify, audit. The act
//! ops (`ops`) are thin adapters that build an [`Action`] and call it.
//!
//! Actions are xa11y element actions on the element behind a typed id. The provider accessor is
//! crate-private and the read methods never call a mutating provider method.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use xa11y::{Element, ElementData, Locator, Provider};

use crate::action::{Action, ActionResult, FocusTarget, Verified};
use crate::approval_ops;
use crate::approve::NoApprover;
use crate::approve::{Answer, Approver, Request};
use crate::audit::NullAudit;
use crate::audit::{AuditRecord, AuditSink, Outcome};
use crate::driver::{A11yDriver, PLAN_APPROVED, PLAN_NONE, PLAN_UNATTENDED};
use crate::error::{A11yError, ActionError};
use crate::id::{NodeId, WindowId};
use crate::launch::{self, check_launch, check_name};
use crate::policy::{Policy, Rule};

/// Longest plan description (characters) shown for one approval; a longer plan is refused.
const MAX_PLAN_SHOWN: usize = 4096;

/// Longest text one action may type, in characters.
pub const MAX_TYPE_CHARS: usize = 4096;

/// Accessibility actions tried, in order, when a click is requested.
const CLICK_ACTIONS: [&str; 4] = ["press", "click", "toggle", "activate"];

/// Most parents followed when checking which window owns a node.
const MAX_OWNER_DEPTH: usize = 64;

/// The focused editable field, as xa11y selects it.
const FOCUSED_FIELD: &str = r#"[focused="true"][editable="true"]"#;

/// How actions are authorized and recorded.
pub(crate) struct Acting {
    pub(crate) policy: Policy,
    approver: Box<dyn Approver>,
    audit: Box<dyn AuditSink>,
    pub(crate) run_id: String,
}

impl Acting {
    /// Nobody to ask, nothing recorded: the default policy asks and every ask is denied.
    pub(crate) fn headless() -> Self {
        Self {
            policy: Policy::default(),
            approver: Box::new(NoApprover),
            audit: Box::new(NullAudit),
            run_id: String::new(),
        }
    }
}

/// What the audit record needs to know, collected while the action runs.
#[derive(Default)]
struct Trail {
    approval: Option<Answer>,
}

/// What validation resolved: the element to act on and whether it is a password field.
#[derive(Default)]
struct Plan {
    password: bool,
    element: Option<Element>,
}

impl A11yDriver {
    /// A driver that acts through the one enforcement path with this policy, approver and audit
    /// sink. `run_id` is written on every audit record.
    pub fn acting(
        provider: Arc<dyn Provider>,
        policy: Policy,
        approver: Box<dyn Approver>,
        audit: Box<dyn AuditSink>,
        run_id: impl Into<String>,
    ) -> Self {
        Self::with_setup(
            provider,
            Acting {
                policy,
                approver,
                audit,
                run_id: run_id.into(),
            },
        )
    }

    /// [`A11yDriver::acting`] over the real provider of this platform (AT-SPI2 on Linux).
    pub fn system_acting(
        policy: Policy,
        approver: Box<dyn Approver>,
        audit: Box<dyn AuditSink>,
        run_id: impl Into<String>,
    ) -> Result<Self, A11yError> {
        Ok(Self::acting(
            xa11y::provider()?,
            policy,
            approver,
            audit,
            run_id,
        ))
    }

    /// Run one action through validation, policy, approval, the platform, verification and audit.
    /// One audit record is written whether the action ran or was refused.
    pub fn execute(&self, action: Action) -> Result<ActionResult, ActionError> {
        let kind = action.kind();
        let target = target_of(&action);
        let text_len = match &action {
            Action::Type { text, .. } => Some(text.chars().count()),
            _ => None,
        };
        let mut trail = Trail::default();
        let outcome = self.run(&action, &mut trail);
        self.acting_setup().audit.record(AuditRecord {
            run_id: self.run_id().to_string(),
            kind,
            target,
            outcome: match &outcome {
                Ok(_) => Outcome::Executed,
                Err(e) => Outcome::Refused(e.to_string()),
            },
            approval: trail.approval,
            text_len,
        });
        outcome
    }

    /// Starts a sequence: `AtStart` asks the human once for the whole plan, `None` asks nothing,
    /// `PerStep` and `PerStepAct` leave every step (every act step) to ask for itself. Any earlier grant is cleared first. The grant
    /// lasts until [`Self::end_plan`].
    pub(crate) fn begin_plan(
        &self,
        steps: &[hf_driver::Step],
        mode: hf_driver::ApprovalMode,
    ) -> Result<(), ActionError> {
        use hf_driver::ApprovalMode;
        self.end_plan();
        let state = match mode {
            ApprovalMode::PerStep | ApprovalMode::PerStepAct => return Ok(()),
            ApprovalMode::None => PLAN_UNATTENDED,
            // Nothing to approve.
            ApprovalMode::AtStart if steps.is_empty() => return Ok(()),
            ApprovalMode::AtStart => {
                let message = describe_plan(steps);
                if message.chars().count() > MAX_PLAN_SHOWN {
                    return Err(ActionError::Refused(
                        "the plan is too long to show for approval".into(),
                    ));
                }
                let request = Request {
                    kind: crate::action::ActionKind::Approve,
                    message,
                };
                let answer = self
                    .acting_setup()
                    .approver
                    .ask(&request, self.acting_setup().policy.approval_timeout());
                self.acting_setup().audit.record(AuditRecord {
                    run_id: self.run_id().to_string(),
                    kind: crate::action::ActionKind::Approve,
                    target: None,
                    outcome: match answer {
                        Answer::Grant => Outcome::Executed,
                        Answer::Deny | Answer::TimedOut => {
                            Outcome::Refused("plan not approved".into())
                        }
                    },
                    approval: Some(answer),
                    text_len: None,
                });
                match answer {
                    Answer::Grant => PLAN_APPROVED,
                    Answer::Deny => return Err(ActionError::NeedsApproval),
                    Answer::TimedOut => return Err(ActionError::TimedOut),
                }
            }
        };
        self.plan_state().store(state, Ordering::SeqCst);
        Ok(())
    }

    /// Ends the plan grant.
    pub(crate) fn end_plan(&self) {
        self.plan_state().store(PLAN_NONE, Ordering::SeqCst);
        self.step_covered().store(true, Ordering::SeqCst);
    }

    fn run(&self, action: &Action, trail: &mut Trail) -> Result<ActionResult, ActionError> {
        let plan = self.validate(action)?;
        self.authorize(action, &plan, trail)?;
        self.perform(action, &plan)
    }

    // ---- validation -------------------------------------------------------------------------

    /// The element behind an id. An id of an older generation is `Stale`; anything else the
    /// reader says (an unknown handle) is passed on.
    fn element(
        &self,
        shown: String,
        generation: u64,
        handle: &str,
    ) -> Result<Element, ActionError> {
        self.lookup(&shown, generation, handle)
            .map_err(|e| match e {
                A11yError::StaleId { .. } => ActionError::Stale(shown),
                other => ActionError::A11y(other),
            })
    }

    fn window_el(&self, id: &WindowId) -> Result<Element, ActionError> {
        self.element(id.to_string(), id.generation, &id.handle)
    }

    fn node_el(&self, id: &NodeId, expect: &Option<WindowId>) -> Result<Element, ActionError> {
        let el = self.element(id.to_string(), id.generation, &id.handle)?;
        self.require_owner(&el, expect, id.to_string())?;
        Ok(el)
    }

    /// `Foreign` unless `el` is the expected window or sits below it.
    fn require_owner(
        &self,
        el: &Element,
        expect: &Option<WindowId>,
        shown: String,
    ) -> Result<(), ActionError> {
        let Some(w) = expect else { return Ok(()) };
        let window = self.window_el(w)?;
        let mut cur = el.clone();
        for _ in 0..MAX_OWNER_DEPTH {
            // Compare platform identity, not `handle`: a real provider hands out a new handle
            // every time a node is fetched, so equal handles would almost never match.
            if window.same_as(&cur)? {
                return Ok(());
            }
            match cur.parent()? {
                Some(p) => cur = p,
                None => break,
            }
        }
        Err(ActionError::Foreign(shown))
    }

    fn validate(&self, action: &Action) -> Result<Plan, ActionError> {
        let mut plan = Plan::default();
        match action {
            Action::Focus {
                target,
                expect_window,
            } => {
                plan.element = Some(match target {
                    FocusTarget::Window(w) => self.window_el(w)?,
                    FocusTarget::Node(n) => self.node_el(n, expect_window)?,
                });
            }
            Action::CloseWindow { window } => {
                let el = self.window_el(window)?;
                if el.data().role != xa11y::Role::Window {
                    return Err(ActionError::Refused(format!("{window} is not a window")));
                }
                plan.element = Some(el);
            }
            Action::Invoke {
                node,
                expect_window,
                ..
            }
            | Action::Click {
                node,
                expect_window,
            } => plan.element = Some(self.node_el(node, expect_window)?),
            Action::SetValue {
                node,
                expect_window,
                ..
            } => {
                let el = self.node_el(node, expect_window)?;
                plan.password = is_password(&el);
                plan.element = Some(el);
            }
            Action::Type {
                node,
                text,
                expect_window,
            } => {
                if text.chars().count() > MAX_TYPE_CHARS {
                    return Err(ActionError::Refused(format!(
                        "text is longer than {MAX_TYPE_CHARS} characters"
                    )));
                }
                let el = match node {
                    Some(n) => self.node_el(n, expect_window)?,
                    None => self.focused_field(expect_window)?,
                };
                plan.password = is_password(&el);
                plan.element = Some(el);
            }
            Action::Launch { program, args } => check_launch(program, args)?,
            Action::Open { target } => check_name("target", target)?,
            // Nothing to validate: these only ask the human.
            Action::Approve { .. } | Action::Handoff { .. } | Action::Checkpoint { .. } => {}
        }
        Ok(plan)
    }

    /// The focused field, or an error that sends nothing: input without a verified target is
    /// never dispatched.
    fn focused_field(&self, expect: &Option<WindowId>) -> Result<Element, ActionError> {
        let provider = self.provider();
        let app = provider
            .focused_app()
            .map_err(|e| ActionError::Unverified(format!("focus cannot be read: {e}")))?;
        let found = Locator::new(Arc::clone(provider), Some(app), FOCUSED_FIELD)
            .elements()
            .map_err(|e| ActionError::Unverified(format!("focus cannot be read: {e}")))?;
        // Deepest match last in document order.
        let el = found
            .into_iter()
            .last()
            .ok_or_else(|| ActionError::Unverified("no focused field".into()))?;
        self.require_owner(&el, expect, "the focused field".into())?;
        Ok(el)
    }

    // ---- policy and approval ----------------------------------------------------------------

    fn authorize(
        &self,
        action: &Action,
        plan: &Plan,
        trail: &mut Trail,
    ) -> Result<(), ActionError> {
        let password = plan.password;
        let kind = action.kind();
        let rule = self.acting_setup().policy.rule(kind);
        if rule == Rule::Deny {
            return Err(ActionError::Denied);
        }
        // Password fields and the approval ops always need the human, whatever the policy says.
        let forced = password || approval_ops::is_approval_kind(kind);
        if rule == Rule::Ask && !forced {
            // The plan's grant stands in for the op's own ask. The audit says who granted: the
            // human (at the plan) or nobody (mode `none`).
            match self.plan_state().load(Ordering::SeqCst) {
                PLAN_APPROVED if self.step_covered().load(Ordering::SeqCst) => {
                    trail.approval = Some(Answer::Grant);
                    return Ok(());
                }
                PLAN_UNATTENDED => return Ok(()),
                _ => {}
            }
        }
        if rule == Rule::Ask || forced {
            let request = Request {
                kind,
                message: describe(action, plan),
            };
            let answer = self
                .acting_setup()
                .approver
                .ask(&request, self.acting_setup().policy.approval_timeout());
            trail.approval = Some(answer);
            return match answer {
                Answer::Grant => Ok(()),
                Answer::Deny => Err(ActionError::NeedsApproval),
                Answer::TimedOut => Err(ActionError::TimedOut),
            };
        }
        Ok(())
    }

    // ---- acting and verifying ---------------------------------------------------------------

    fn perform(&self, action: &Action, plan: &Plan) -> Result<ActionResult, ActionError> {
        // Every element action has a target after validation; the approval ops have none.
        let target = || {
            plan.element
                .as_ref()
                .ok_or(ActionError::Unsupported("no target"))
        };
        match action {
            Action::Focus { target: t, .. } => {
                focus(target()?, matches!(t, FocusTarget::Window(_)))
            }
            Action::CloseWindow { .. } => close_window(self.provider(), target()?),
            Action::Invoke { name, .. } => {
                do_action(target()?, name)?;
                Ok(ActionResult::dispatched(Verified::Unverifiable)
                    .with_reason("the platform does not report the effect of an action"))
            }
            Action::Click { .. } => {
                let el = target()?;
                let name = CLICK_ACTIONS
                    .iter()
                    .find(|a| el.data().actions.iter().any(|x| x == *a))
                    .ok_or_else(|| {
                        ActionError::Refused(
                            "no accessible action to click; pointer input is not available".into(),
                        )
                    })?;
                do_action(el, name)?;
                Ok(ActionResult::dispatched(Verified::Unverifiable)
                    .with_reason(format!("invoked the {name} action")))
            }
            Action::SetValue { value, .. } => {
                let el = target()?;
                el.set_value(value)?;
                if plan.password {
                    return Ok(ActionResult::dispatched(Verified::Unverifiable)
                        .with_reason("password field: value not read back"));
                }
                Ok(match fresh(el) {
                    Ok(d) => match d.value {
                        Some(v) => ActionResult::dispatched(verdict(v == *value)),
                        None => ActionResult::dispatched(Verified::Unverifiable)
                            .with_reason("the field reports no value"),
                    },
                    Err(e) => read_back_failed(&e),
                })
            }
            Action::Type { text, .. } => {
                let el = target()?;
                el.type_text(text)?;
                if plan.password {
                    return Ok(ActionResult::dispatched(Verified::Unverifiable)
                        .with_reason("password field: text not read back"));
                }
                Ok(match fresh(el) {
                    Ok(d) => match d.value {
                        Some(v) => ActionResult::dispatched(verdict(v.ends_with(text.as_str()))),
                        None => ActionResult::dispatched(Verified::Unverifiable)
                            .with_reason("the field reports no value"),
                    },
                    Err(e) => read_back_failed(&e),
                })
            }
            // `authorize` only lets these through on a grant.
            Action::Approve { .. } | Action::Handoff { .. } | Action::Checkpoint { .. } => {
                Ok(approval_ops::granted(action))
            }
            Action::Launch { program, args } => {
                let pid = launch::launch(program, args)?;
                Ok(ActionResult::dispatched(Verified::Unverifiable)
                    .with_reason("started; no window was checked")
                    .with_pid(pid))
            }
            Action::Open { target } => {
                launch::open(target)?;
                Ok(ActionResult::dispatched(Verified::Unverifiable)
                    .with_reason("handed to the default handler"))
            }
        }
    }
}

/// Focus a window (bring it to the front) or a node, then read the state back.
fn focus(el: &Element, window: bool) -> Result<ActionResult, ActionError> {
    if window {
        el.activate()?;
    } else {
        el.focus()?;
    }
    let s = match fresh(el) {
        Ok(d) => d.states,
        Err(e) => return Ok(read_back_failed(&e)),
    };
    let on = if window {
        s.focused || s.active
    } else {
        s.focused
    };
    Ok(ActionResult::dispatched(verdict(on)).with_reason(if on {
        "focus read back"
    } else {
        "focus did not move to the element; the toolkit or compositor may refuse focus changes (for example a window that is not active on Wayland)"
    }))
}

/// Closes a window: presses its Close button if the tree has one, else asks xa11y to close it
/// (which only works for X11 windows). The window may stay open (a save prompt), so the result
/// is never "verified".
fn close_window(
    provider: &Arc<dyn Provider>,
    window: &Element,
) -> Result<ActionResult, ActionError> {
    if let Some(button) = close_button(provider, window)? {
        let name = CLICK_ACTIONS
            .iter()
            .find(|a| button.data().actions.iter().any(|x| x == *a))
            .ok_or(ActionError::Unsupported(
                "the Close button has no accessible action",
            ))?;
        do_action(&button, name)?;
        return Ok(ActionResult::dispatched(Verified::Unverifiable).with_reason(
            "pressed the window's Close button; the app may ask to save and the window may stay open",
        ));
    }
    match window.close() {
        Ok(()) => Ok(ActionResult::dispatched(Verified::Unverifiable).with_reason(
            "asked the platform to close the window; the app may ask to save and the window may stay open",
        )),
        Err(xa11y::Error::Unsupported { .. }) => Err(ActionError::Unsupported(
            "this window has no Close button and the platform cannot close it with accessibility alone",
        )),
        Err(e) => Err(ActionError::from(e)),
    }
}

/// The window's Close button: the first button named `Close` in the window's subtree, in tree
/// order (window chrome comes before content). The search is rooted at the window, so a match is
/// always inside it; parent links are not used because real providers do not always return a
/// chain that ends at the window.
fn close_button(
    provider: &Arc<dyn Provider>,
    window: &Element,
) -> Result<Option<Element>, ActionError> {
    let found = Locator::new(
        Arc::clone(provider),
        Some(window.data().clone()),
        r#"button[name="Close"]"#,
    )
    .elements()?;
    Ok(found.into_iter().next())
}

/// One accessibility action by name; the common ones have their own xa11y call.
fn do_action(el: &Element, name: &str) -> Result<(), ActionError> {
    match name {
        "press" => el.press(),
        "toggle" => el.toggle(),
        other => el.perform_action(other),
    }
    .map_err(ActionError::from)
}

/// The element as the platform reports it now. xa11y element data is a snapshot, so this reads
/// the parent's children again and picks the same node (by platform identity: handles differ
/// between fetches on a real provider).
fn fresh(el: &Element) -> Result<ElementData, ActionError> {
    let Some(parent) = el.parent()? else {
        return Ok(el.data().clone());
    };
    parent
        .children()?
        .into_iter()
        .find(|c| c.same_as(el).unwrap_or(false))
        .map(|c| c.data().clone())
        .ok_or_else(|| ActionError::A11y(A11yError::UnknownId("the element is gone".into())))
}

/// The action was sent; only reading its effect failed. That is reported as unverified, never as
/// a refusal: a caller who retries would send the same input twice.
fn read_back_failed(e: &ActionError) -> ActionResult {
    ActionResult::dispatched(Verified::Unverifiable)
        .with_reason(format!("sent; reading the result back failed: {e}"))
}

/// Whether the element is a password field, read again now. If the state cannot be read, it is
/// treated as a password field: the human is asked.
fn is_password(el: &Element) -> bool {
    el.data().states.password || fresh(el).map_or(true, |d| d.states.password)
}

fn verdict(ok: bool) -> Verified {
    if ok {
        Verified::True
    } else {
        Verified::False
    }
}

fn target_of(action: &Action) -> Option<String> {
    match action {
        Action::Focus { target, .. } => Some(match target {
            FocusTarget::Window(w) => w.to_string(),
            FocusTarget::Node(n) => n.to_string(),
        }),
        Action::CloseWindow { window } => Some(window.to_string()),
        Action::Invoke { node, .. }
        | Action::SetValue { node, .. }
        | Action::Click { node, .. } => Some(node.to_string()),
        Action::Type { node, .. } => node.as_ref().map(ToString::to_string),
        Action::Launch { program, .. } => Some(program.clone()),
        Action::Open { .. }
        | Action::Approve { .. }
        | Action::Handoff { .. }
        | Action::Checkpoint { .. } => None,
    }
}

/// What the human sees: the action, the element it acts on, and for a launch or open exactly what
/// will run, every argument quoted. Never includes typed text or values.
fn describe(action: &Action, plan: &Plan) -> String {
    let pw = if plan.password {
        " (password field)"
    } else {
        ""
    };
    let on = plan
        .element
        .as_ref()
        .map_or_else(String::new, |el| format!(" on {}", label(el)));
    match action {
        Action::Focus { .. } => format!("Focus{on}"),
        Action::CloseWindow { .. } => format!("Close window{}", on.trim_start_matches(" on")),
        Action::Invoke { name, .. } => format!("Invoke the {name:?} action{on}"),
        Action::SetValue { .. } => format!("Set a value{on}{pw}"),
        Action::Click { .. } => format!("Click{on}"),
        Action::Type { text, .. } => {
            format!("Type {} characters{on}{pw}", text.chars().count())
        }
        Action::Launch { program, args } => describe_launch(program, args),
        Action::Open { target } => format!("Open {target:?}"),
        Action::Approve { message }
        | Action::Handoff { message }
        | Action::Checkpoint { message } => message.clone(),
    }
}

/// The element's role and name, quoted.
fn label(el: &Element) -> String {
    let d = el.data();
    match &d.name {
        Some(n) => format!("{:?} {n:?}", d.role),
        None => format!("{:?}", d.role),
    }
}

/// The program and every argument, each quoted so boundaries and control characters are visible.
/// Nothing is shortened: a launch too long to show is refused before anyone is asked
/// ([`check_launch`]).
fn describe_launch(program: &str, args: &[String]) -> String {
    let shown: Vec<String> = args.iter().map(|a| format!("{a:?}")).collect();
    if shown.is_empty() {
        return format!("Launch {program:?}");
    }
    format!("Launch {program:?} with arguments: {}", shown.join(" "))
}

/// The plan as the human sees it: every step with its target and arguments. Typed text and
/// values are shown by length only, like the single-op requests.
fn describe_plan(steps: &[hf_driver::Step]) -> String {
    let mut out = format!("Run {} steps:", steps.len());
    for (i, s) in steps.iter().enumerate() {
        out.push_str(&format!("\n{}. {}", i + 1, s.op));
        if let Some(t) = &s.target {
            out.push_str(&format!(" {t:?}"));
        }
        if !s.args.is_null() {
            out.push_str(&format!(" {}", redact(&s.args)));
        }
    }
    out
}

fn redact(v: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Object(m) => Value::Object(
            m.iter()
                .map(|(k, x)| match (k.as_str(), x) {
                    ("text" | "value", Value::String(s)) => (
                        k.clone(),
                        Value::from(format!("<{} characters>", s.chars().count())),
                    ),
                    ("text" | "value", _) => (k.clone(), Value::from("<hidden>")),
                    _ => (k.clone(), redact(x)),
                })
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(redact).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use serde_json::json;

    fn step(op: &str, args: serde_json::Value) -> hf_driver::Step {
        hf_driver::Step {
            op: op.into(),
            target: Some("g1:n1".into()),
            args,
        }
    }

    #[test]
    fn the_plan_shows_steps_and_hides_typed_text_and_values() {
        let shown = describe_plan(&[
            step("type_text", json!({ "text": "hunter2" })),
            step(
                "set_value",
                json!({ "value": 12345, "expect_window": "g1:w1" }),
            ),
            step("launch", json!({ "program": "true", "args": ["a b"] })),
        ]);
        assert!(shown.contains("Run 3 steps"), "{shown}");
        assert!(shown.contains("<7 characters>"), "{shown}");
        assert!(
            !shown.contains("hunter2") && !shown.contains("12345"),
            "{shown}"
        );
        assert!(shown.contains(r#""a b""#), "{shown}");
        assert!(shown.contains("launch"), "{shown}");
    }
}
