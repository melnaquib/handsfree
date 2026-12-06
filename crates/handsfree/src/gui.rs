//! The GUI start hook (FR-005): the placeholder, and the outcome contract.

/// The GUI could not start.
#[derive(Debug, thiserror::Error)]
#[error("GUI start failed: {0}")]
pub struct GuiError(pub String);

/// How the GUI hook ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuiOutcome {
    /// The hook returned and handsfree keeps running (placeholder, or no GUI).
    Detached,
    /// The user quit the GUI; handsfree stops.
    Closed,
}

/// Something that starts the GUI.
pub trait GuiLauncher {
    /// Start the GUI. A real GUI blocks here until its window closes.
    ///
    /// # Errors
    /// Returns [`GuiError`] when the GUI cannot start.
    fn start(&self) -> Result<GuiOutcome, GuiError>;
}

/// Call the GUI hook once. A failure is a warning, not a stop (FR-005): it
/// reports [`GuiOutcome::Detached`] so MCP keeps running.
///
/// Synchronous on purpose: a real GUI blocks and needs the main thread, so it
/// must never run as a task on the runtime.
pub fn start_gui(launcher: &dyn GuiLauncher) -> GuiOutcome {
    match launcher.start() {
        Ok(outcome) => outcome,
        Err(err) => {
            tracing::warn!(error = %err, "GUI did not start; MCP keeps running");
            GuiOutcome::Detached
        }
    }
}

/// Shows the tray from `hf-gui`.
#[cfg(feature = "gui")]
#[derive(Debug, Default)]
pub struct EguiGui;

#[cfg(feature = "gui")]
impl GuiLauncher for EguiGui {
    fn start(&self) -> Result<GuiOutcome, GuiError> {
        // From here on a plan can ask the human. Without the GUI nothing is installed and every
        // approval is denied.
        if !hf_driver::human::install(confirm_box, notify_box) {
            tracing::debug!("the driver dialogs were already installed");
        }
        hf_gui::set_highlight_test(std::sync::Arc::new(highlight_test));
        hf_gui::run().map_err(|e| GuiError(e.to_string()))?;
        Ok(GuiOutcome::Closed)
    }
}

/// What the tray's "Highlight test" does: a fixed rectangle with a title and a description through
/// the platform-aware [`crate::highlight::Overlay`], the same one the `handsfree highlight` command
/// uses (the GNOME extension on GNOME, the tray's egui overlay elsewhere). The error text is why it
/// could not be shown; the tray logs it as a warning.
///
/// # Errors
/// The settings could not be read, or the overlay is unavailable.
#[cfg(feature = "gui")]
fn highlight_test() -> Result<(), String> {
    use crate::highlight::{Item, Overlay, Rect};
    let settings = hf_config::Settings::load().map_err(|e| e.to_string())?;
    let rect = Rect::new(200, 200, 320, 160).map_err(|e| e.to_string())?;
    let item = Item::new(rect)
        .with_title("handsfree")
        .with_descr("highlight test");
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    Overlay::detect(desktop.as_deref(), settings.highlight.style())
        .try_show(&[item], None)
        .map_err(|e| e.to_string())
}

/// The driver's Yes/No question as a native box, awaited. Only Yes is true.
#[cfg(feature = "gui")]
fn confirm_box(
    title: String,
    message: String,
    timeout: Option<std::time::Duration>,
) -> hf_driver::human::DialogFuture {
    Box::pin(async move {
        hf_gui::confirm_async(&title, &message, hf_gui::MessageLevel::Warning, timeout).await
    })
}

/// The driver's message as a native box with OK, awaited. Only OK is true.
#[cfg(feature = "gui")]
fn notify_box(
    title: String,
    message: String,
    timeout: Option<std::time::Duration>,
) -> hf_driver::human::DialogFuture {
    Box::pin(async move {
        hf_gui::ask_async(
            &title,
            &message,
            hf_gui::MessageLevel::Info,
            hf_gui::MessageButtons::Ok,
            timeout,
        )
        .await
            == Some(hf_gui::MessageDialogResult::Ok)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    struct Counting(Cell<u32>);
    impl GuiLauncher for Counting {
        fn start(&self) -> Result<GuiOutcome, GuiError> {
            self.0.set(self.0.get() + 1);
            Ok(GuiOutcome::Detached)
        }
    }

    struct Failing;
    impl GuiLauncher for Failing {
        fn start(&self) -> Result<GuiOutcome, GuiError> {
            Err(GuiError("no display".into()))
        }
    }

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);
    impl Write for Buf {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .map_err(|_| std::io::ErrorKind::Other)?
                .extend_from_slice(data);
            Ok(data.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn hook_is_called_exactly_once() {
        let gui = Counting(Cell::new(0));
        start_gui(&gui);
        assert_eq!(gui.0.get(), 1);
    }

    #[test]
    fn failure_is_a_warning_not_a_panic() {
        let buf = Buf::default();
        let writer = buf.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .finish();
        let outcome = tracing::subscriber::with_default(subscriber, || start_gui(&Failing));
        assert_eq!(outcome, GuiOutcome::Detached);
        let out = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
        assert!(out.contains("WARN"), "{out}");
        assert!(out.contains("no display"), "{out}");
    }

    /// The two boxes fit the driver's hook. They are never called here: that would open a box.
    #[cfg(feature = "gui")]
    #[test]
    fn the_boxes_are_driver_dialogs() {
        let _: [hf_driver::human::DialogFn; 2] = [super::confirm_box, super::notify_box];
    }
}
