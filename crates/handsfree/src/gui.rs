//! The GUI start hook. A placeholder until the GUI epic lands (FR-005).

/// The GUI could not start.
#[derive(Debug, thiserror::Error)]
#[error("GUI start failed: {0}")]
pub struct GuiError(pub String);

/// Something that starts the GUI.
pub trait GuiLauncher {
    /// Start the GUI. A real GUI blocks here until its window closes.
    ///
    /// # Errors
    /// Returns [`GuiError`] when the GUI cannot start.
    fn start(&self) -> Result<(), GuiError>;
}

/// Logs that there is no GUI yet and returns.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlaceholderGui;

impl GuiLauncher for PlaceholderGui {
    fn start(&self) -> Result<(), GuiError> {
        tracing::info!("GUI not implemented yet (placeholder)");
        Ok(())
    }
}

/// Call the GUI hook once. A failure is a warning, not a stop (FR-005).
///
/// Synchronous on purpose: a real GUI blocks and needs the main thread, so it
/// must never run as a task on the runtime.
pub fn start_gui(launcher: &dyn GuiLauncher) {
    if let Err(err) = launcher.start() {
        tracing::warn!(error = %err, "GUI did not start; MCP keeps running");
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
        fn start(&self) -> Result<(), GuiError> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
    }

    struct Failing;
    impl GuiLauncher for Failing {
        fn start(&self) -> Result<(), GuiError> {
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
    fn placeholder_starts_ok() {
        assert!(PlaceholderGui.start().is_ok());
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
        tracing::subscriber::with_default(subscriber, || start_gui(&Failing));
        let out = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
        assert!(out.contains("WARN"), "{out}");
        assert!(out.contains("no display"), "{out}");
    }
}
