//! A provider for action tests: xa11y's mock tree plus a small write-through overlay.
//!
//! The mock only records actions; it never changes a value or the focus. The overlay applies
//! `set_value`, `type_text`, `focus` and `activate` to what later reads return, so read-back
//! verification can be tested. Every call is still forwarded to the mock, whose action log
//! (`calls`) shows what was sent. Not a platform implementation.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use xa11y::mock::MockProvider;
use xa11y::{ElementData, Provider, Result, ShellSurfaceKind, Subscription};

#[derive(Default)]
struct State {
    values: HashMap<u64, String>,
    focused: Option<u64>,
    active: Option<u64>,
    ignore_writes: bool,
    password_names: HashSet<String>,
    vanish_after_write: bool,
    gone: HashSet<u64>,
    /// Name of the window that gets a synthetic Close button.
    close_button_in: Option<String>,
    close_presses: usize,
    close_unsupported: bool,
    close_parent: Option<ElementData>,
}

/// Handle of the synthetic Close button; far above any handle the mock hands out.
const CLOSE_BUTTON: u64 = 9000;

pub struct Overlay {
    inner: Arc<MockProvider>,
    st: Mutex<State>,
}

impl Overlay {
    pub fn new(inner: Arc<MockProvider>) -> Arc<Self> {
        // The mock's second window is a copy of the first and also reports itself active; the
        // overlay makes the main window (handle 1) the only active one.
        Arc::new(Self {
            inner,
            st: Mutex::new(State {
                active: Some(1),
                ..State::default()
            }),
        })
    }

    /// Accept writes without applying them: a read-back mismatch.
    pub fn set_ignore_writes(&self, on: bool) {
        self.lock().ignore_writes = on;
    }

    /// After a write, the written node disappears from later reads: the action was sent but the
    /// read-back cannot find the element (a dialog that closed, for example).
    pub fn vanish_after_write(&self, on: bool) {
        self.lock().vanish_after_write = on;
    }

    /// The window with this name gets a child button named `Close` with a `press` action. The
    /// mock tree has none; this lets the close-window path be tested. Presses show in `calls()`.
    pub fn add_close_button(&self, window_name: &str) {
        self.lock().close_button_in = Some(window_name.to_string());
    }

    /// Closing a window fails as unsupported, as on a native Wayland window.
    pub fn close_unsupported(&self, on: bool) {
        self.lock().close_unsupported = on;
    }

    /// Reads report the node with this name as a password field.
    pub fn mark_password(&self, name: &str) {
        self.lock().password_names.insert(name.to_string());
    }

    /// Every call the mock recorded, as `action` or `action:argument`, with the node handle.
    pub fn calls(&self) -> Vec<(u64, String)> {
        let presses = self.lock().close_presses;
        let own = (0..presses).map(|_| (CLOSE_BUTTON, "press".to_string()));
        self.inner
            .actions()
            .into_iter()
            .map(|(h, a, arg)| (h, arg.map_or(a.clone(), |x| format!("{a}:{x}"))))
            .chain(own)
            .collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.st.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn patch(&self, mut d: ElementData) -> ElementData {
        let s = self.lock();
        if let Some(v) = s.values.get(&d.handle) {
            d.value = Some(v.clone());
        }
        if s.focused.is_some() {
            d.states.focused = s.focused == Some(d.handle);
        }
        if s.active.is_some() && d.role == xa11y::Role::Window {
            let on = s.active == Some(d.handle);
            d.states.focused = on;
            d.states.active = on;
        }
        if d.name
            .as_ref()
            .is_some_and(|n| s.password_names.contains(n))
        {
            d.states.password = true;
        }
        d
    }

    fn patch_all(&self, v: Vec<ElementData>) -> Vec<ElementData> {
        let gone = self.lock().gone.clone();
        v.into_iter()
            .filter(|d| !gone.contains(&d.handle))
            .map(|d| self.patch(d))
            .collect()
    }
}

macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        $(fn $name(&self, el: &ElementData $(, $arg: $ty)*) -> $ret {
            self.inner.$name(el $(, $arg)*)
        })*
    };
}

impl Provider for Overlay {
    fn get_children(&self, element: Option<&ElementData>) -> Result<Vec<ElementData>> {
        let mut found = self
            .inner
            .get_children(element)
            .map(|v| self.patch_all(v))?;
        let owner = self.lock().close_button_in.clone();
        if let (Some(el), Some(name)) = (element, owner) {
            if el.name.as_deref() == Some(name.as_str()) && el.role == xa11y::Role::Window {
                self.lock().close_parent = Some(el.clone());
                found.push(close_button_data());
            }
        }
        Ok(found)
    }
    fn app_windows(&self, app: &ElementData) -> Result<Vec<ElementData>> {
        self.inner.app_windows(app).map(|v| self.patch_all(v))
    }
    fn get_parent(&self, element: &ElementData) -> Result<Option<ElementData>> {
        if element.handle == CLOSE_BUTTON {
            let parent = self.lock().close_parent.clone();
            return Ok(parent.map(|p| self.patch(p)));
        }
        self.inner
            .get_parent(element)
            .map(|p| p.map(|d| self.patch(d)))
    }
    fn list_apps(&self) -> Result<Vec<ElementData>> {
        self.inner.list_apps()
    }
    fn unlisted_apps(&self) -> Result<Vec<String>> {
        self.inner.unlisted_apps()
    }
    fn splits_app_across_entries(&self) -> bool {
        self.inner.splits_app_across_entries()
    }
    fn app_roots(&self, app: &ElementData) -> Result<Vec<ElementData>> {
        self.inner.app_roots(app)
    }
    fn focused_app(&self) -> Result<ElementData> {
        self.inner.focused_app()
    }
    fn list_shell_surfaces(&self) -> Result<Vec<(ShellSurfaceKind, ElementData)>> {
        self.inner.list_shell_surfaces()
    }
    fn identity(&self, el: &ElementData) -> Result<xa11y::NodeIdentity> {
        self.inner.identity(el)
    }
    fn revalidate(&self, el: &ElementData) -> Result<()> {
        if el.handle == CLOSE_BUTTON {
            return Ok(());
        }
        self.inner.revalidate(el)
    }
    fn subscribe(&self, el: &ElementData) -> Result<Subscription> {
        self.inner.subscribe(el)
    }

    fn focus(&self, el: &ElementData) -> Result<()> {
        self.inner.focus(el)?;
        let mut s = self.lock();
        if !s.ignore_writes {
            s.focused = Some(el.handle);
        }
        Ok(())
    }
    fn activate(&self, el: &ElementData) -> Result<()> {
        self.inner.activate(el)?;
        let mut s = self.lock();
        if !s.ignore_writes {
            s.active = Some(el.handle);
        }
        Ok(())
    }
    fn set_value(&self, el: &ElementData, value: &str) -> Result<()> {
        self.inner.set_value(el, value)?;
        let mut s = self.lock();
        if s.vanish_after_write {
            s.gone.insert(el.handle);
        }
        if !s.ignore_writes {
            s.values.insert(el.handle, value.to_string());
        }
        Ok(())
    }
    fn type_text(&self, el: &ElementData, text: &str) -> Result<()> {
        self.inner.type_text(el, text)?;
        let mut s = self.lock();
        if s.vanish_after_write {
            s.gone.insert(el.handle);
        }
        if !s.ignore_writes {
            let now = s
                .values
                .get(&el.handle)
                .cloned()
                .or_else(|| el.value.clone())
                .unwrap_or_default();
            s.values.insert(el.handle, format!("{now}{text}"));
        }
        Ok(())
    }

    fn close(&self, el: &ElementData) -> Result<()> {
        if self.lock().close_unsupported {
            return Err(xa11y::Error::Unsupported {
                feature: "native window management".into(),
            });
        }
        self.inner.close(el)
    }

    fn press(&self, el: &ElementData) -> Result<()> {
        if el.handle == CLOSE_BUTTON {
            self.lock().close_presses += 1;
            return Ok(());
        }
        self.inner.press(el)
    }

    forward! {
        blur() -> Result<()>;
        toggle() -> Result<()>;
        select() -> Result<()>;
        expand() -> Result<()>;
        collapse() -> Result<()>;
        show_menu() -> Result<()>;
        increment() -> Result<()>;
        decrement() -> Result<()>;
        scroll_into_view() -> Result<()>;
        set_numeric_value(v: f64) -> Result<()>;
        set_text_selection(a: u32, b: u32) -> Result<()>;
        perform_action(name: &str) -> Result<()>;
        minimize() -> Result<()>;
        maximize() -> Result<()>;
        enter_fullscreen() -> Result<()>;
        restore() -> Result<()>;
        move_to(x: i32, y: i32) -> Result<()>;
        resize_to(w: u32, h: u32) -> Result<()>;
    }
}

fn close_button_data() -> ElementData {
    let mut d = ElementData::for_role(xa11y::Role::Button);
    d.handle = CLOSE_BUTTON;
    d.name = Some("Close".into());
    d.actions = vec!["press".into()];
    d.states.enabled = true;
    d.states.visible = true;
    d
}
