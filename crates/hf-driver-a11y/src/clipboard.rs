//! The clipboard behind the `clipboard_copy` and `clipboard_paste` steps.
//!
//! The platform clipboard ([`ArboardClipboard`]) and the key input ([`KeySender`]) sit behind
//! small traits so tests use fakes and never touch the real clipboard. The text itself is never
//! logged and never put in an error: only its length is ever reported.

use std::fmt;
use std::str::FromStr;
use std::sync::Mutex;
use std::time::Duration;

use hf_driver::StepError;

/// Largest text a step accepts, in bytes (1 MiB).
pub const MAX_TEXT_BYTES: usize = 1 << 20;
/// Shortest wait between the paste chord and the restore.
pub const RESTORE_MIN: Duration = Duration::from_millis(200);
/// Longest wait between the paste chord and the restore.
pub const RESTORE_MAX: Duration = Duration::from_secs(2);
/// Wait added for each byte of text, so a slow app has read a long text before the restore.
const RESTORE_PER_BYTE: Duration = Duration::from_micros(2);
/// The chord of `clipboard_paste` when the caller gives none.
pub const DEFAULT_CHORD: &str = "ctrl+v";

/// How long to wait after the paste chord before restoring: a minimum, growing with the text
/// length, with a maximum.
pub fn restore_delay(len: usize) -> Duration {
    let per_byte = RESTORE_PER_BYTE.saturating_mul(u32::try_from(len).unwrap_or(u32::MAX));
    RESTORE_MIN.saturating_add(per_byte).min(RESTORE_MAX)
}

/// A clipboard or key input failure. Its message names the cause, never the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipError(String);

impl ClipError {
    pub fn new(message: impl Into<String>) -> Self {
        ClipError(message.into())
    }
}

impl fmt::Display for ClipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ClipError {}

/// A key combination: modifiers and one key, such as `ctrl+shift+v`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chord {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    /// One ASCII letter or digit (lower case), or `insert`.
    pub key: String,
}

impl FromStr for Chord {
    type Err = ClipError;

    fn from_str(s: &str) -> Result<Self, ClipError> {
        let bad = || ClipError::new(format!("not a key chord: {s:?}"));
        let lower = s.trim().to_ascii_lowercase();
        let mut parts: Vec<&str> = lower.split('+').map(str::trim).collect();
        let key = parts.pop().filter(|k| !k.is_empty()).ok_or_else(bad)?;
        let single = key.len() == 1 && key.bytes().all(|b| b.is_ascii_alphanumeric());
        if !single && key != "insert" {
            return Err(bad());
        }
        let mut chord = Chord {
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            key: key.to_owned(),
        };
        for m in parts {
            let flag = match m {
                "ctrl" | "control" => &mut chord.ctrl,
                "shift" => &mut chord.shift,
                "alt" => &mut chord.alt,
                "meta" | "super" | "cmd" => &mut chord.meta,
                _ => return Err(bad()),
            };
            if *flag {
                return Err(bad());
            }
            *flag = true;
        }
        Ok(chord)
    }
}

/// The text of the system clipboard.
pub trait Clipboard: Send + fmt::Debug {
    /// The text on the clipboard, or `None` when it holds none (empty, or not text).
    fn get_text(&mut self) -> Result<Option<String>, ClipError>;
    fn set_text(&mut self, text: &str) -> Result<(), ClipError>;
}

/// Sends a key chord to the focused element.
pub trait KeySender: Send + Sync + fmt::Debug {
    fn send(&self, chord: &Chord) -> Result<(), ClipError>;
}

/// The key sender used until the key input of bead hf-vfj.4 exists: it always fails.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoKeys;

impl KeySender for NoKeys {
    fn send(&self, _chord: &Chord) -> Result<(), ClipError> {
        Err(ClipError::new(
            "there is no key input yet to send the paste chord",
        ))
    }
}

/// The system clipboard through arboard. The arboard clipboard is opened on first use and kept:
/// on Linux the text is only served while it is alive. If it cannot be opened the operation
/// fails at once, and the next one tries again.
#[derive(Default)]
pub struct ArboardClipboard {
    handle: Option<arboard::Clipboard>,
}

impl fmt::Debug for ArboardClipboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ArboardClipboard")
            .field("open", &self.handle.is_some())
            .finish()
    }
}

impl ArboardClipboard {
    fn open(&mut self) -> Result<&mut arboard::Clipboard, ClipError> {
        if self.handle.is_none() {
            self.handle = Some(
                arboard::Clipboard::new()
                    .map_err(|e| ClipError::new(format!("clipboard not available: {e}")))?,
            );
        }
        self.handle
            .as_mut()
            .ok_or_else(|| ClipError::new("clipboard not available"))
    }
}

impl Clipboard for ArboardClipboard {
    fn get_text(&mut self) -> Result<Option<String>, ClipError> {
        match self.open()?.get_text() {
            Ok(text) => Ok(Some(text)),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(e) => Err(ClipError::new(format!("could not read the clipboard: {e}"))),
        }
    }

    fn set_text(&mut self, text: &str) -> Result<(), ClipError> {
        self.open()?
            .set_text(text)
            .map_err(|e| ClipError::new(format!("could not set the clipboard: {e}")))
    }
}

/// What `clipboard_paste` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasteOutcome {
    /// The paste chord was sent.
    pub dispatched: bool,
    /// The previous text was written back.
    pub restored: bool,
}

/// The clipboard and key input of a driver. Steps use it one at a time.
#[derive(Debug)]
pub struct ClipboardPort {
    clipboard: Mutex<Box<dyn Clipboard>>,
    keys: Box<dyn KeySender>,
    delay: fn(usize) -> Duration,
}

impl Default for ClipboardPort {
    fn default() -> Self {
        Self::new(Box::new(ArboardClipboard::default()), Box::new(NoKeys))
    }
}

fn check_len(text: &str) -> Result<(), StepError> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(StepError::BadArgs(format!(
            "the text is {} bytes, the limit is {MAX_TEXT_BYTES}",
            text.len()
        )));
    }
    Ok(())
}

impl ClipboardPort {
    pub fn new(clipboard: Box<dyn Clipboard>, keys: Box<dyn KeySender>) -> Self {
        ClipboardPort {
            clipboard: Mutex::new(clipboard),
            keys,
            delay: restore_delay,
        }
    }

    /// Replaces the restore delay function (tests use none).
    pub fn with_delay(mut self, delay: fn(usize) -> Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets the clipboard text.
    pub fn copy(&self, text: &str) -> Result<(), StepError> {
        check_len(text)?;
        let mut clipboard = self.lock();
        clipboard.set_text(text).map_err(StepError::failed)
    }

    /// Puts `text` on the clipboard, sends the paste chord, waits, and puts the previous text
    /// back if the clipboard still holds `text`.
    pub fn paste(&self, text: &str, chord: Option<&str>) -> Result<PasteOutcome, StepError> {
        check_len(text)?;
        let chord: Chord = chord
            .unwrap_or(DEFAULT_CHORD)
            .parse()
            .map_err(|e: ClipError| StepError::BadArgs(e.to_string()))?;
        let mut clipboard = self.lock();
        let previous = clipboard.get_text().unwrap_or(None);
        clipboard.set_text(text).map_err(StepError::failed)?;
        let sent = self.keys.send(&chord);
        if sent.is_ok() {
            std::thread::sleep((self.delay)(text.len()));
        }
        let restored = match previous {
            Some(previous) if matches!(clipboard.get_text(), Ok(Some(now)) if now == text) => {
                clipboard.set_text(&previous).is_ok()
            }
            _ => false,
        };
        match sent {
            Ok(()) => Ok(PasteOutcome {
                dispatched: true,
                restored,
            }),
            Err(e) => Err(StepError::failed(ClipError::new(format!(
                "no paste was made: {e}"
            )))),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Box<dyn Clipboard>> {
        self.clipboard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "clipboard_tests.rs"]
mod tests;
