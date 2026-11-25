//! Modal dialogs for code that needs a human: [`Dialogs::ask`] and the yes/no shortcut
//! [`Dialogs::confirm`].
//!
//! Any thread holding a [`Dialogs`] handle can ask and block for the answer; only the
//! [`DialogHost`], which lives in the GUI, can answer, so only the human can. Anything that is
//! not an explicit button press is not a yes: a timeout is [`Answer::TimedOut`], a closed window
//! or a gone GUI is [`Answer::Closed`], and [`Dialogs::confirm`] treats both as `false`.
//!
//! Concurrent requests queue and are shown one at a time, oldest first.

use std::any::Any;
use std::collections::VecDeque;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use eframe::egui;
use hf_driver_a11y::{ActionKind, Answer as DriverAnswer, Approver, Request};

/// The symbol next to the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// Information.
    Info,
    /// A question.
    Question,
    /// A warning.
    Warning,
    /// An error.
    Error,
}

impl Icon {
    fn glyph(self) -> &'static str {
        match self {
            Self::Info => "i",
            Self::Question => "?",
            Self::Warning => "!",
            Self::Error => "x",
        }
    }
}

/// A dialog button. `id` is what an [`Answer`] reports; `label` is what the user sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Button {
    /// Stable identifier.
    pub id: &'static str,
    /// Text on the button.
    pub label: &'static str,
}

impl Button {
    /// "Yes".
    pub const YES: Self = Self::new(YES_ID, "Yes");
    /// "No".
    pub const NO: Self = Self::new("no", "No");
    /// "OK".
    pub const OK: Self = Self::new("ok", "OK");
    /// "Cancel".
    pub const CANCEL: Self = Self::new("cancel", "Cancel");

    /// A button with its own id and label.
    #[must_use]
    pub const fn new(id: &'static str, label: &'static str) -> Self {
        Self { id, label }
    }
}

const YES_ID: &str = "yes";

/// What the human did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer<V> {
    /// A button was pressed; `value` is what the input held at that moment.
    Button {
        /// Which button.
        id: &'static str,
        /// The input's value.
        value: V,
    },
    /// Nobody answered within the timeout. The default button was **not** pressed.
    TimedOut,
    /// The window was closed, or there is no GUI to ask.
    Closed,
}

/// An input shown in the dialog above the buttons.
pub trait Input: Send + 'static {
    /// What the input yields when a button is pressed.
    type Value: Send + 'static;
    /// Draw the input.
    fn ui(&mut self, ui: &mut egui::Ui);
    /// The current value.
    fn value(&self) -> Self::Value;
}

/// No input: a plain message dialog.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoInput;

impl Input for NoInput {
    type Value = ();
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn value(&self) {}
}

/// A labelled single-line text field.
#[derive(Debug, Clone, Default)]
pub struct Text {
    label: String,
    value: String,
}

impl Text {
    /// A field called `label` that starts out holding `initial`.
    #[must_use]
    pub fn new(label: &str, initial: &str) -> Self {
        Self {
            label: label.into(),
            value: initial.into(),
        }
    }
}

impl Input for Text {
    type Value = String;
    fn ui(&mut self, ui: &mut egui::Ui) {
        labelled_edit(ui, &self.label, &mut self.value, false);
    }
    fn value(&self) -> String {
        self.value.clone()
    }
}

/// A labelled single-line text field that hides what is typed.
#[derive(Debug, Clone, Default)]
pub struct Password(Text);

impl Password {
    /// A field called `label`; it starts empty.
    #[must_use]
    pub fn new(label: &str) -> Self {
        Self(Text::new(label, ""))
    }
}

impl Input for Password {
    type Value = String;
    fn ui(&mut self, ui: &mut egui::Ui) {
        labelled_edit(ui, &self.0.label, &mut self.0.value, true);
    }
    fn value(&self) -> String {
        self.0.value.clone()
    }
}

fn labelled_edit(ui: &mut egui::Ui, label: &str, value: &mut String, password: bool) {
    ui.horizontal(|ui| {
        let label = ui.label(label);
        ui.add(egui::TextEdit::singleline(value).password(password))
            .labelled_by(label.id);
    });
}

/// An [`Input`] with its value type erased, so requests of any type share one queue.
trait ErasedInput: Send {
    fn ui(&mut self, ui: &mut egui::Ui);
    fn finish(self: Box<Self>) -> Box<dyn Any + Send>;
}

impl<I: Input> ErasedInput for I {
    fn ui(&mut self, ui: &mut egui::Ui) {
        Input::ui(self, ui);
    }
    fn finish(self: Box<Self>) -> Box<dyn Any + Send> {
        Box::new(self.value())
    }
}

enum Reply {
    Button {
        id: &'static str,
        value: Box<dyn Any + Send>,
    },
    TimedOut,
}

struct Pending {
    title: String,
    message: String,
    icon: Icon,
    input: Box<dyn ErasedInput>,
    buttons: Vec<Button>,
    default: String,
    deadline: Option<Instant>,
    focused: bool,
    reply: mpsc::Sender<Reply>,
}

/// Asks the human. Cloneable and sendable; it cannot answer.
#[derive(Debug, Clone)]
pub struct Dialogs {
    tx: mpsc::Sender<Pending>,
}

/// The answering side. Lives in the GUI; not `Clone`.
pub struct DialogHost {
    rx: mpsc::Receiver<Pending>,
    queue: VecDeque<Pending>,
}

impl std::fmt::Debug for Pending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pending")
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for DialogHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogHost")
            .field("queued", &self.queue.len())
            .finish_non_exhaustive()
    }
}

/// A connected handle and host.
#[must_use]
pub fn channel() -> (Dialogs, DialogHost) {
    let (tx, rx) = mpsc::channel();
    (
        Dialogs { tx },
        DialogHost {
            rx,
            queue: VecDeque::new(),
        },
    )
}

impl Dialogs {
    /// Show a dialog and block until it is answered, times out or closes.
    ///
    /// `default` is the id of the button that has the focus (so Enter presses it).
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn ask<I: Input>(
        &self,
        title: &str,
        message: &str,
        icon: Icon,
        input: I,
        buttons: &[Button],
        default: &str,
        timeout: Option<Duration>,
    ) -> Answer<I::Value> {
        let (reply, rx) = mpsc::channel();
        let pending = Pending {
            title: title.into(),
            message: message.into(),
            icon,
            input: Box::new(input),
            buttons: buttons.to_vec(),
            default: default.into(),
            deadline: timeout.map(|t| Instant::now() + t),
            focused: false,
            reply,
        };
        // On failure the pending value (and its reply sender) is dropped: nobody can answer.
        if self.tx.send(pending).is_err() {
            return Answer::Closed;
        }
        let reply = match timeout {
            Some(t) => rx.recv_timeout(t),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match reply {
            Ok(Reply::Button { id, value }) => match value.downcast::<I::Value>() {
                Ok(value) => Answer::Button { id, value: *value },
                Err(_) => Answer::Closed,
            },
            Ok(Reply::TimedOut) | Err(RecvTimeoutError::Timeout) => Answer::TimedOut,
            Err(RecvTimeoutError::Disconnected) => Answer::Closed,
        }
    }

    /// A Yes/No question whose default is No. A timeout, a closed window and a missing GUI are
    /// all `false`: only a press of Yes is `true`.
    #[must_use]
    pub fn confirm(
        &self,
        title: &str,
        message: &str,
        icon: Icon,
        timeout: Option<Duration>,
    ) -> bool {
        let buttons = [Button::YES, Button::NO];
        let answer = self.ask(
            title,
            message,
            icon,
            NoInput,
            &buttons,
            Button::NO.id,
            timeout,
        );
        matches!(answer, Answer::Button { id: YES_ID, .. })
    }
}

impl DialogHost {
    /// Move newly arrived requests into the queue and answer the expired ones.
    fn poll(&mut self) {
        while let Ok(p) = self.rx.try_recv() {
            self.queue.push_back(p);
        }
        let now = Instant::now();
        self.queue.retain(|p| {
            let expired = p.deadline.is_some_and(|d| d <= now);
            if expired {
                let _ = p.reply.send(Reply::TimedOut);
            }
            !expired
        });
    }

    /// How many requests are waiting, the one on screen included.
    pub fn pending(&mut self) -> usize {
        self.poll();
        self.queue.len()
    }

    /// Draw the oldest request, if any, and answer it when the human does.
    pub fn show(&mut self, ctx: &egui::Context) {
        self.poll();
        // New requests can arrive at any time; egui only repaints on events.
        ctx.request_repaint_after(Duration::from_millis(100));
        let Some(p) = self.queue.front_mut() else {
            return;
        };
        let mut open = true;
        let mut pressed = None;
        egui::Window::new(p.title.clone())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(p.icon.glyph()).strong().size(24.0));
                    ui.label(&p.message);
                });
                p.input.ui(ui);
                ui.horizontal(|ui| {
                    for button in &p.buttons {
                        let response = ui.button(button.label);
                        if !p.focused && button.id == p.default {
                            response.request_focus();
                        }
                        if response.clicked() {
                            pressed = Some(button.id);
                        }
                    }
                });
            });
        p.focused = true;
        if let Some(id) = pressed {
            if let Some(p) = self.queue.pop_front() {
                let value = p.input.finish();
                let _ = p.reply.send(Reply::Button { id, value });
            }
        } else if !open {
            // Dropping the request drops its reply sender: the asker sees `Closed`.
            self.queue.pop_front();
        }
    }
}

/// Connects the driver's [`Approver`] to the dialogs: a request raised by the driver becomes a
/// Yes/No dialog, and only the human's press of Yes grants it.
#[derive(Debug, Clone)]
pub struct DialogApprover(Dialogs);

impl DialogApprover {
    /// An approver that asks through `dialogs`.
    #[must_use]
    pub fn new(dialogs: Dialogs) -> Self {
        Self(dialogs)
    }
}

impl Approver for DialogApprover {
    fn ask(&self, request: &Request, timeout: Duration) -> DriverAnswer {
        let title = match request.kind {
            ActionKind::Handoff => "Handoff",
            ActionKind::Checkpoint => "Checkpoint",
            _ => "Approval needed",
        };
        let buttons = [Button::YES, Button::NO];
        match self.0.ask(
            title,
            &request.message,
            Icon::Question,
            NoInput,
            &buttons,
            Button::NO.id,
            Some(timeout),
        ) {
            Answer::Button { id: YES_ID, .. } => DriverAnswer::Grant,
            Answer::TimedOut => DriverAnswer::TimedOut,
            Answer::Button { .. } | Answer::Closed => DriverAnswer::Deny,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;
    use std::thread;

    const LONG: Option<Duration> = Some(Duration::from_secs(10));

    fn wait_for(host: &mut DialogHost, n: usize) {
        while host.pending() < n {
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Show the oldest dialog, click `label`, and let the asker finish.
    fn click(host: &mut DialogHost, label: &str) {
        let mut harness = Harness::new_ui(|ui| host.show(&ui.ctx().clone()));
        harness.run();
        harness.get_by_label(label).click();
        harness.run();
    }

    #[test]
    fn confirm_is_true_only_for_yes() {
        let (dialogs, mut host) = channel();
        for (label, want) in [("Yes", true), ("No", false)] {
            let d = dialogs.clone();
            let t =
                thread::spawn(move || d.confirm("Title", "Open the file?", Icon::Question, LONG));
            wait_for(&mut host, 1);
            click(&mut host, label);
            assert_eq!(t.join().unwrap(), want, "{label}");
        }
    }

    #[test]
    fn the_dialog_shows_the_message_and_both_buttons() {
        let (dialogs, mut host) = channel();
        let t =
            thread::spawn(move || dialogs.confirm("Sure?", "Run the macro?", Icon::Warning, LONG));
        wait_for(&mut host, 1);
        let mut harness = Harness::new_ui(|ui| host.show(&ui.ctx().clone()));
        harness.run();
        let _ = harness.get_by_label("Run the macro?");
        let _ = harness.get_by_label("Yes");
        harness.get_by_label("No").click();
        harness.run();
        drop(harness);
        assert!(!t.join().unwrap());
    }

    #[test]
    fn a_text_input_reports_its_value_with_the_button() {
        let (dialogs, mut host) = channel();
        let t = thread::spawn(move || {
            dialogs.ask(
                "Name",
                "Name the macro",
                Icon::Question,
                Text::new("Name", "hello"),
                &[Button::OK, Button::CANCEL],
                "ok",
                LONG,
            )
        });
        wait_for(&mut host, 1);
        click(&mut host, "OK");
        assert_eq!(
            t.join().unwrap(),
            Answer::Button {
                id: "ok",
                value: "hello".to_string()
            }
        );
    }

    #[test]
    fn nobody_answering_is_timed_out_and_not_a_yes() {
        let (dialogs, mut host) = channel();
        let t = thread::spawn(move || {
            dialogs.ask(
                "t",
                "m",
                Icon::Info,
                NoInput,
                &[Button::YES, Button::NO],
                "no",
                Some(Duration::from_millis(30)),
            )
        });
        assert_eq!(t.join().unwrap(), Answer::TimedOut);
        // The expired request must not stay on screen.
        thread::sleep(Duration::from_millis(40));
        assert_eq!(host.pending(), 0);
    }

    #[test]
    fn a_gone_host_is_closed_and_confirm_says_no() {
        let (dialogs, host) = channel();
        drop(host);
        assert!(!dialogs.confirm("t", "m", Icon::Info, None));
        let answer = dialogs.ask("t", "m", Icon::Info, NoInput, &[Button::OK], "ok", None);
        assert_eq!(answer, Answer::Closed);
    }

    #[test]
    fn requests_are_shown_oldest_first() {
        let (dialogs, mut host) = channel();
        let d1 = dialogs.clone();
        let t1 = thread::spawn(move || d1.confirm("one", "first", Icon::Info, LONG));
        wait_for(&mut host, 1);
        let t2 = thread::spawn(move || dialogs.confirm("two", "second", Icon::Info, LONG));
        wait_for(&mut host, 2);
        click(&mut host, "Yes");
        assert!(t1.join().unwrap());
        assert_eq!(host.pending(), 1);
        click(&mut host, "No");
        assert!(!t2.join().unwrap());
    }

    #[test]
    fn the_approver_grants_only_on_yes() {
        let (dialogs, mut host) = channel();
        let approver = DialogApprover::new(dialogs);
        let request = Request {
            kind: ActionKind::Handoff,
            message: "go?".into(),
        };
        for (label, want) in [("Yes", DriverAnswer::Grant), ("No", DriverAnswer::Deny)] {
            let a = approver.clone();
            let r = request.clone();
            let t = thread::spawn(move || Approver::ask(&a, &r, Duration::from_secs(10)));
            wait_for(&mut host, 1);
            click(&mut host, label);
            assert_eq!(t.join().unwrap(), want, "{label}");
        }
        assert_eq!(
            Approver::ask(&approver, &request, Duration::from_millis(20)),
            DriverAnswer::TimedOut
        );
    }
}
