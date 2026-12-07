//! `press_key` against a recording input backend: no display needed.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::{Arc, Mutex};

use hf_driver::StepError;
use hf_driver_a11y::{A11yDriver, PressKeyStepInput};
use pmcp::RequestHandlerExtra;
use xa11y::input::{InputProvider, InputSim, Key, MouseButton, Point, ScrollDelta};
use xa11y::Result as XaResult;

/// Records the key events it is given, in order.
#[derive(Default)]
struct Recording(Mutex<Vec<String>>);

impl InputProvider for Recording {
    fn pointer_move(&self, _: Point) -> XaResult<()> {
        Ok(())
    }
    fn pointer_down(&self, _: MouseButton) -> XaResult<()> {
        Ok(())
    }
    fn pointer_up(&self, _: MouseButton) -> XaResult<()> {
        Ok(())
    }
    fn pointer_click(&self, _: Point, _: MouseButton, _: u32) -> XaResult<()> {
        Ok(())
    }
    fn pointer_scroll(&self, _: Point, _: ScrollDelta) -> XaResult<()> {
        Ok(())
    }
    fn key_down(&self, key: &Key) -> XaResult<()> {
        self.0.lock().unwrap().push(format!("down {key:?}"));
        Ok(())
    }
    fn key_up(&self, key: &Key) -> XaResult<()> {
        self.0.lock().unwrap().push(format!("up {key:?}"));
        Ok(())
    }
    fn type_text(&self, text: &str) -> XaResult<()> {
        self.0.lock().unwrap().push(format!("text {text}"));
        Ok(())
    }
    fn pointer_drag(
        &self,
        _: Point,
        _: Point,
        _: MouseButton,
        _: std::time::Duration,
    ) -> XaResult<()> {
        Ok(())
    }
}

async fn press(d: &A11yDriver, key: &str) -> Result<bool, StepError> {
    d.press_key(
        PressKeyStepInput {
            run_cxt: None,
            key: key.into(),
        },
        RequestHandlerExtra::default(),
    )
    .await
    .map(|o| o.dispatched)
}

fn driver() -> (A11yDriver, Arc<Recording>) {
    let rec = Arc::new(Recording::default());
    let sim = InputSim::new(rec.clone());
    (A11yDriver::default().with_input(sim), rec)
}

#[tokio::test]
async fn a_key_is_pressed_and_released() {
    let (d, rec) = driver();
    assert!(press(&d, "enter").await.unwrap());
    assert_eq!(*rec.0.lock().unwrap(), ["down Enter", "up Enter"]);
}

#[tokio::test]
async fn modifiers_are_held_around_the_key() {
    let (d, rec) = driver();
    press(&d, "Ctrl+L").await.unwrap();
    assert_eq!(
        *rec.0.lock().unwrap(),
        ["down Ctrl", "down Char('l')", "up Char('l')", "up Ctrl"]
    );
}

#[tokio::test]
async fn a_bad_key_is_refused_and_sends_nothing() {
    let (d, rec) = driver();
    assert!(matches!(
        press(&d, "banana").await,
        Err(StepError::BadArgs(_))
    ));
    assert!(rec.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn text_is_typed_with_the_keyboard_into_the_focus() {
    let (d, rec) = driver();
    let out = d
        .type_keys(
            hf_driver_a11y::TypeKeysStepInput {
                run_cxt: None,
                text: "trips to spain".into(),
            },
            RequestHandlerExtra::default(),
        )
        .await
        .unwrap();
    assert!(out.dispatched);
    assert_eq!(*rec.0.lock().unwrap(), ["text trips to spain"]);
}
