//! Modal dialogs for code that needs a human: [`ask`] and the yes/no shortcut [`confirm`].
//!
//! Any thread can call them and block for the answer; only the [`DialogHost`], which lives in the
//! GUI, can answer, so only the human can. Anything that is not an explicit button press is not
//! a yes: a timeout is [`Answer::TimedOut`], a closed window or no GUI is [`Answer::Closed`], and
//! [`confirm`] treats both as `false`.
//!
//! Concurrent requests queue and are shown one at a time, oldest first.

use std::any::Any;
use std::collections::VecDeque;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use eframe::egui;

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

/// Ready-made button labels for [`ask`].
pub const BUTTON_YES: &str = "Yes";
/// "No".
pub const BUTTON_NO: &str = "No";
/// "OK".
pub const BUTTON_OK: &str = "OK";
/// "Cancel".
pub const BUTTON_CANCEL: &str = "Cancel";

/// What the human did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer<V> {
    /// A button was pressed; `value` is what the input held at that moment.
    Button {
        /// The label of the button.
        label: String,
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
        labelled_edit(ui, &self.label, &mut self.value);
    }
    fn value(&self) -> String {
        self.value.clone()
    }
}

fn labelled_edit(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        let label = ui.label(label);
        ui.add(egui::TextEdit::singleline(value))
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
        label: String,
        value: Box<dyn Any + Send>,
    },
    TimedOut,
}

struct Pending {
    title: String,
    message: String,
    icon: Icon,
    input: Box<dyn ErasedInput>,
    buttons: Vec<String>,
    default: String,
    deadline: Option<Instant>,
    focused: bool,
    reply: mpsc::Sender<Reply>,
}

/// Where requests go: set when the GUI starts, so any thread can ask.
static ASKERS: Mutex<Option<mpsc::Sender<Pending>>> = Mutex::new(None);

/// The answering side. Lives in the GUI.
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

/// Start taking requests: from now on [`ask`] and [`confirm`] show their dialogs through the
/// returned host.
pub(crate) fn install() -> DialogHost {
    let (tx, rx) = mpsc::channel();
    if let Ok(mut askers) = ASKERS.lock() {
        *askers = Some(tx);
    }
    DialogHost {
        rx,
        queue: VecDeque::new(),
    }
}

/// Show a dialog and block until it is answered, times out or closes.
///
/// `buttons` are the labels; `default` is the label of the one that has the focus (so Enter
/// presses it).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn ask<I: Input>(
    title: &str,
    message: &str,
    icon: Icon,
    input: I,
    buttons: &[&str],
    default: &str,
    timeout: Option<Duration>,
) -> Answer<I::Value> {
    let (reply, rx) = mpsc::channel();
    let pending = Pending {
        title: title.into(),
        message: message.into(),
        icon,
        input: Box::new(input),
        buttons: buttons.iter().map(|b| (*b).to_string()).collect(),
        default: default.into(),
        deadline: timeout.map(|t| Instant::now() + t),
        focused: false,
        reply,
    };
    // On failure the pending value (and its reply sender) is dropped: nobody can answer.
    let sent = ASKERS
        .lock()
        .ok()
        .and_then(|askers| askers.as_ref().map(|tx| tx.send(pending).is_ok()));
    if sent != Some(true) {
        return Answer::Closed;
    }
    let reply = match timeout {
        Some(t) => rx.recv_timeout(t),
        None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
    };
    match reply {
        Ok(Reply::Button { label, value }) => match value.downcast::<I::Value>() {
            Ok(value) => Answer::Button {
                label,
                value: *value,
            },
            Err(_) => Answer::Closed,
        },
        Ok(Reply::TimedOut) | Err(RecvTimeoutError::Timeout) => Answer::TimedOut,
        Err(RecvTimeoutError::Disconnected) => Answer::Closed,
    }
}

/// A Yes/No question whose default is No. A timeout, a closed window and a missing GUI are
/// all `false`: only a press of Yes is `true`.
#[must_use]
pub fn confirm(title: &str, message: &str, icon: Icon, timeout: Option<Duration>) -> bool {
    let answer = ask(
        title,
        message,
        icon,
        NoInput,
        &[BUTTON_YES, BUTTON_NO],
        BUTTON_NO,
        timeout,
    );
    matches!(answer, Answer::Button { label, .. } if label == BUTTON_YES)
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

    /// Draw the oldest request, if any, in an egui [`Modal`](egui::Modal) and answer it when the human
    /// does. Escape or a click outside closes it.
    pub fn show(&mut self, ctx: &egui::Context) {
        self.poll();
        // New requests can arrive at any time; egui only repaints on events.
        ctx.request_repaint_after(Duration::from_millis(100));
        let Some(p) = self.queue.front_mut() else {
            return;
        };
        let mut pressed = None;
        let modal = egui::Modal::new(egui::Id::unique("hf-dialog")).show(ctx, |ui| {
            ui.heading(&p.title);
            ui.horizontal(|ui| {
                ui.label(p.icon.glyph());
                ui.label(&p.message);
            });
            p.input.ui(ui);
            ui.horizontal(|ui| {
                for button in &p.buttons {
                    let response = ui.button(button);
                    if !p.focused && *button == p.default {
                        response.request_focus();
                    }
                    if response.clicked() {
                        pressed = Some(button.clone());
                    }
                }
            });
        });
        p.focused = true;
        if let Some(label) = pressed {
            if let Some(p) = self.queue.pop_front() {
                let value = p.input.finish();
                let _ = p.reply.send(Reply::Button { label, value });
            }
        } else if modal.should_close() {
            // Dropping the request drops its reply sender: the asker sees `Closed`.
            self.queue.pop_front();
        }
    }
}

/// A host nobody can ask through, for tests of the app.
#[cfg(test)]
pub(crate) fn detached() -> DialogHost {
    DialogHost {
        rx: mpsc::channel().1,
        queue: VecDeque::new(),
    }
}

/// Tests share the one global asker, so they run one at a time.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
