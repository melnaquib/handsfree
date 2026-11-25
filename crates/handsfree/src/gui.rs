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

/// Opens the egui window from `hf-gui`.
#[cfg(feature = "gui")]
#[derive(Debug)]
pub struct EguiGui {
    settings: hf_config::Settings,
    settings_path: std::path::PathBuf,
    dialogs: std::sync::Mutex<Option<hf_gui::DialogHost>>,
}

#[cfg(feature = "gui")]
impl EguiGui {
    /// A window showing `settings`, saved to `settings_path`; it shows the dialogs of `dialogs`.
    #[must_use]
    pub fn new(
        settings: hf_config::Settings,
        settings_path: std::path::PathBuf,
        dialogs: hf_gui::DialogHost,
    ) -> Self {
        Self {
            settings,
            settings_path,
            dialogs: std::sync::Mutex::new(Some(dialogs)),
        }
    }
}

#[cfg(feature = "gui")]
impl GuiLauncher for EguiGui {
    fn start(&self) -> Result<GuiOutcome, GuiError> {
        let dialogs = self
            .dialogs
            .lock()
            .ok()
            .and_then(|mut g| g.take())
            .ok_or_else(|| GuiError("the GUI was already started".into()))?;
        hf_gui::run(self.settings.clone(), self.settings_path.clone(), dialogs)
            .map_err(|e| GuiError(e.to_string()))?;
        Ok(GuiOutcome::Closed)
    }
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
}
