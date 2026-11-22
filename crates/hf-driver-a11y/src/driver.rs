//! The read driver: a thin layer over an xa11y [`Provider`].
//!
//! xa11y parses and matches selectors, walks and captures trees. This layer only issues typed ids
//! (an id-to-[`Element`] table per snapshot generation), applies caps, shapes results and
//! redacts. Reads never change the desktop.
//!
//! Snapshot generations: [`A11yDriver::list_windows`] and the listings in `search`/`tree` that
//! start from the whole desktop begin a new generation and clear the table, so an id issued
//! earlier is rejected as stale.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use xa11y::{App, Element, ElementData, Provider};

use crate::error::A11yError;
use crate::id::WindowId;
use crate::model::{Bounds, WindowInfo};

/// Shown instead of a password value.
pub const REDACTED: &str = "[redacted]";

struct State {
    generation: u64,
    next: u64,
    elements: HashMap<String, Element>,
    /// Application name and pid of each registered window.
    apps: HashMap<String, (String, Option<u32>)>,
}

/// Read access to the desktop through an xa11y provider.
pub struct A11yDriver {
    provider: Arc<dyn Provider>,
    state: Mutex<State>,
}

impl A11yDriver {
    pub fn new(provider: Arc<dyn Provider>) -> Self {
        Self {
            provider,
            state: Mutex::new(State {
                generation: 1,
                next: 0,
                elements: HashMap::new(),
                apps: HashMap::new(),
            }),
        }
    }

    /// The real provider of this platform (AT-SPI2 on Linux).
    pub fn system() -> Result<Self, A11yError> {
        Ok(Self::new(xa11y::provider()?))
    }

    pub fn provider(&self) -> &Arc<dyn Provider> {
        &self.provider
    }

    pub fn generation(&self) -> u64 {
        self.lock().generation
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Starts a new snapshot generation; ids of older ones become stale.
    pub(crate) fn begin_snapshot(&self) -> u64 {
        let mut s = self.lock();
        s.generation += 1;
        s.elements.clear();
        s.apps.clear();
        s.generation
    }

    /// Stores an element under a fresh handle of the given generation.
    pub(crate) fn register(&self, generation: u64, prefix: char, element: Element) -> String {
        let mut s = self.lock();
        s.next += 1;
        let handle = format!("{prefix}{}", s.next);
        if s.generation == generation {
            s.elements.insert(handle.clone(), element);
        }
        handle
    }

    /// The element behind an id, or the reason it cannot be used.
    pub(crate) fn lookup(
        &self,
        shown: &str,
        generation: u64,
        handle: &str,
    ) -> Result<Element, A11yError> {
        let s = self.lock();
        if generation != s.generation {
            return Err(A11yError::StaleId {
                id: shown.to_string(),
                generation,
                current: s.generation,
            });
        }
        s.elements
            .get(handle)
            .cloned()
            .ok_or_else(|| A11yError::UnknownId(shown.to_string()))
    }

    /// All windows; starts a new snapshot generation.
    pub fn list_windows(&self) -> Result<Vec<WindowInfo>, A11yError> {
        let generation = self.begin_snapshot();
        let mut out = Vec::new();
        for app in App::list_with(Arc::clone(&self.provider))? {
            let app_name = app.data.name.clone().unwrap_or_default();
            // An app that does not expose windows is skipped, not fatal.
            let Ok(windows) = app.windows() else { continue };
            for w in windows {
                let pid = w.data().pid.or(app.data.pid);
                let info = window_info(generation, w.data(), &app_name, pid);
                let handle = self.register(generation, 'w', w);
                self.lock()
                    .apps
                    .insert(handle.clone(), (app_name.clone(), pid));
                out.push(WindowInfo {
                    id: WindowId::new(generation, handle),
                    ..info
                });
            }
        }
        Ok(out)
    }

    /// Info for the given windows, one result per id: as captured at listing, after a check that
    /// the window still exists.
    pub fn window_infos(&self, ids: &[WindowId]) -> Vec<Result<WindowInfo, A11yError>> {
        ids.iter()
            .map(|id| {
                let shown = id.to_string();
                let el = self.lookup(&shown, id.generation, &id.handle)?;
                el.check_alive()
                    .map_err(|_| A11yError::UnknownId(shown.clone()))?;
                let (app, pid) = self
                    .lock()
                    .apps
                    .get(&id.handle)
                    .cloned()
                    .unwrap_or_default();
                let info = window_info(id.generation, el.data(), &app, pid);
                Ok(WindowInfo {
                    id: id.clone(),
                    ..info
                })
            })
            .collect()
    }
}

pub(crate) fn bounds(d: &ElementData) -> Option<Bounds> {
    d.bounds.map(|r| Bounds {
        x: r.x,
        y: r.y,
        w: i32::try_from(r.width).unwrap_or(i32::MAX),
        h: i32::try_from(r.height).unwrap_or(i32::MAX),
    })
}

fn window_info(generation: u64, d: &ElementData, app: &str, pid: Option<u32>) -> WindowInfo {
    let s = &d.states;
    let state = if s.minimized == Some(true) {
        "minimized"
    } else if s.maximized == Some(true) {
        "maximized"
    } else if s.fullscreen == Some(true) {
        "fullscreen"
    } else {
        ""
    };
    WindowInfo {
        id: WindowId::new(generation, String::new()),
        title: d.name.clone().unwrap_or_default(),
        app: app.to_string(),
        pid,
        bounds: bounds(d),
        focused: s.focused || s.active,
        state: state.to_string(),
    }
}
