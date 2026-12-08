//! Accessibility driver: plain steps over xa11y. A step is an associated function of [`A11yDriver`] that does its job on the
//! [`Target`] it is given, calling xa11y directly; it can be called as it is. They are not
//! registered with `hf_driver` yet. Nothing here decides whether a step
//! may run: that belongs to whatever calls it inside a plan.

mod clipboard;
mod driver;
mod info;
mod keys;
mod steps;
mod steps_act;
mod steps_read;
mod target;
mod windows;

pub use clipboard::{
    restore_delay, ArboardClipboard, Chord, ClipError, Clipboard, ClipboardPort, KeySender, NoKeys,
    PasteOutcome, DEFAULT_CHORD, MAX_TEXT_BYTES,
};
pub use driver::A11yDriver;
pub use info::{Bounds, NodeInfo, WindowInfo, REDACTED};
pub use keys::{parse_key, KeyPress};
pub use steps_act::*;
pub use steps_read::*;
pub use target::Target;
pub use windows::{
    do_window_op, title_candidates, GnomeWindows, NoWindows, WindowError, WindowManager, WindowOp,
};
