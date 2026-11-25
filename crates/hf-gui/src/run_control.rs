//! Run and record control: the state machine behind the Record, Pause and
//! Stop menu items, and the hook the Run and Capture engines will implement.
//! The GUI never records anything itself; it only calls [`RunControl`].

use crate::menu::MenuAction;
use std::fmt::Debug;

/// Whether a recording is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    /// Nothing is recording.
    Idle,
    /// Recording.
    Recording,
    /// Recording is paused.
    Paused,
}

/// The state after `action`, or `None` when the action is not valid now.
#[must_use]
pub fn transition(state: RunState, action: MenuAction) -> Option<RunState> {
    match (state, action) {
        (RunState::Idle | RunState::Paused, MenuAction::Record) => Some(RunState::Recording),
        (RunState::Recording, MenuAction::Pause) => Some(RunState::Paused),
        (RunState::Recording | RunState::Paused, MenuAction::Stop) => Some(RunState::Idle),
        _ => None,
    }
}

/// What the Run and Capture engines implement.
pub trait RunControl: Debug {
    /// Start or resume recording.
    ///
    /// # Errors
    /// A short message when it cannot.
    fn record(&mut self) -> Result<(), String>;
    /// Pause recording.
    ///
    /// # Errors
    /// A short message when it cannot.
    fn pause(&mut self) -> Result<(), String>;
    /// Stop recording.
    ///
    /// # Errors
    /// A short message when it cannot.
    fn stop(&mut self) -> Result<(), String>;
}

/// Logs the request and succeeds; stands in until the engines exist.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlaceholderControl;

impl RunControl for PlaceholderControl {
    fn record(&mut self) -> Result<(), String> {
        tracing::info!("record requested (no run engine yet)");
        Ok(())
    }
    fn pause(&mut self) -> Result<(), String> {
        tracing::info!("pause requested (no run engine yet)");
        Ok(())
    }
    fn stop(&mut self) -> Result<(), String> {
        tracing::info!("stop requested (no run engine yet)");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use RunState::{Idle, Paused, Recording};

    #[test]
    fn every_state_and_action_pair() {
        let table = [
            (Idle, MenuAction::Record, Some(Recording)),
            (Idle, MenuAction::Pause, None),
            (Idle, MenuAction::Stop, None),
            (Recording, MenuAction::Record, None),
            (Recording, MenuAction::Pause, Some(Paused)),
            (Recording, MenuAction::Stop, Some(Idle)),
            (Paused, MenuAction::Record, Some(Recording)),
            (Paused, MenuAction::Pause, None),
            (Paused, MenuAction::Stop, Some(Idle)),
        ];
        for (state, action, want) in table {
            assert_eq!(transition(state, action), want, "{state:?} {action:?}");
        }
        assert_eq!(transition(Idle, MenuAction::Quit), None);
    }

    #[test]
    fn placeholder_always_succeeds() {
        let mut c = PlaceholderControl;
        assert!(c.record().is_ok() && c.pause().is_ok() && c.stop().is_ok());
    }
}
