//! The accessibility driver: a thin layer over an xa11y [`Provider`].
//!
//! xa11y parses and matches selectors, walks and captures trees. This layer only issues typed ids
//! (an id-to-[`Element`] table per snapshot generation), applies caps, shapes results and
//! redacts. Read methods never change the desktop; everything that does goes through
//! [`A11yDriver::execute`] (see `acting`).
//!
//! Snapshot generations: [`A11yDriver::list_windows`] and the listings in `search`/`tree` that
//! start from the whole desktop begin a new generation and clear the table, so an id issued
//! earlier is rejected as stale.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use xa11y::{App, Element, ElementData, Provider};

use crate::acting::Acting;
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

/// What the driver shares between its handles: the provider, the id table and the acting setup.
pub(crate) struct Inner {
    provider: Arc<dyn Provider>,
    state: Mutex<State>,
    pub(crate) acting: Acting,
    /// Runs started so far; numbers the run ids.
    runs: AtomicU64,
}

/// The driver of the desktop through an xa11y provider. A cheap handle: clones share the provider
/// and the id table, so a run (`start_run`) and the caller see the same snapshot generations.
#[derive(Clone)]
pub struct A11yDriver {
    inner: Arc<Inner>,
    run: Arc<RunState>,
}

/// What belongs to one run and is not shared with other runs: its id (written on every audit
/// record) and what the plan of its running sequence covers.
struct RunState {
    id: String,
    /// `PLAN_NONE`, `PLAN_APPROVED` (the human approved the plan) or `PLAN_UNATTENDED` (mode
    /// `none`: nobody was asked).
    plan: AtomicU8,
    /// Whether the plan approval covers the step that runs now (false for a step that takes
    /// values from earlier results: the human saw only a placeholder).
    step_covered: AtomicBool,
}

pub(crate) const PLAN_NONE: u8 = 0;
pub(crate) const PLAN_APPROVED: u8 = 1;
pub(crate) const PLAN_UNATTENDED: u8 = 2;

impl RunState {
    fn new(id: String) -> Arc<Self> {
        Arc::new(Self {
            id,
            plan: AtomicU8::new(PLAN_NONE),
            step_covered: AtomicBool::new(true),
        })
    }
}

impl A11yDriver {
    /// A driver that can look and cannot act: its policy asks and nobody answers, so every action
    /// is refused. For acting, see [`A11yDriver::acting`].
    pub fn new(provider: Arc<dyn Provider>) -> Self {
        Self::with_setup(provider, Acting::headless())
    }

    pub(crate) fn with_setup(provider: Arc<dyn Provider>, acting: Acting) -> Self {
        Self {
            run: RunState::new(acting.run_id.clone()),
            inner: Arc::new(Inner {
                provider,
                state: Mutex::new(State {
                    generation: 1,
                    next: 0,
                    elements: HashMap::new(),
                    apps: HashMap::new(),
                }),
                acting,
                runs: AtomicU64::new(0),
            }),
        }
    }

    /// A handle for a new run: it shares the provider and the id table but has its own run id
    /// (`<id>#<n>`) and its own plan grant.
    pub(crate) fn new_run(&self) -> Self {
        let n = self.inner.runs.fetch_add(1, Ordering::SeqCst) + 1;
        Self {
            inner: Arc::clone(&self.inner),
            run: RunState::new(format!("{}#{n}", self.inner.acting.run_id)),
        }
    }

    pub(crate) fn run_id(&self) -> &str {
        &self.run.id
    }

    pub(crate) fn plan_state(&self) -> &AtomicU8 {
        &self.run.plan
    }

    pub(crate) fn step_covered(&self) -> &AtomicBool {
        &self.run.step_covered
    }

    /// The real provider of this platform (AT-SPI2 on Linux).
    pub fn system() -> Result<Self, A11yError> {
        Ok(Self::new(xa11y::provider()?))
    }

    /// The provider behind this driver. Crate-private on purpose: a provider has mutating
    /// methods, and only the enforcement path in `acting` may use them.
    pub(crate) fn provider(&self) -> &Arc<dyn Provider> {
        &self.inner.provider
    }

    pub(crate) fn acting_setup(&self) -> &Acting {
        &self.inner.acting
    }

    pub fn generation(&self) -> u64 {
        self.lock().generation
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.inner.state.lock().unwrap_or_else(|e| e.into_inner())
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
        for app in App::list_with(Arc::clone(&self.inner.provider))? {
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
