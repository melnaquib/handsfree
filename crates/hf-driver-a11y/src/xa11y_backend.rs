//! Backend over xa11y (AT-SPI2 on Linux, AXUIElement on Mac, UI Automation on Windows).
//!
//! Handles are issued by this backend and map to live xa11y elements in a cache. The cache is
//! replaced on every [`A11yBackend::windows`] call, which is also when the driver starts a new
//! snapshot generation, so a handle never outlives its generation.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use xa11y::{App, AppExt, Element};

use crate::backend::{A11yBackend, RawNode, RawWindow};
use crate::error::A11yError;
use crate::model::Bounds;

#[derive(Default)]
struct Cache {
    next: u64,
    elements: HashMap<String, Element>,
}

impl Cache {
    fn add(&mut self, prefix: &str, e: Element) -> String {
        self.next += 1;
        let handle = format!("{prefix}{}", self.next);
        self.elements.insert(handle.clone(), e);
        handle
    }
}

#[derive(Default)]
pub struct Xa11yBackend {
    cache: Mutex<Cache>,
}

impl Xa11yBackend {
    pub fn new() -> Self {
        Self::default()
    }

    fn cache(&self) -> std::sync::MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn map_err(e: xa11y::Error) -> A11yError {
    match e {
        xa11y::Error::PermissionDenied { instructions } => A11yError::Unavailable(instructions),
        xa11y::Error::AccessibilityNotEnabled { app, instructions } => {
            A11yError::Unavailable(format!("{app}: {instructions}"))
        }
        xa11y::Error::ElementStale { element, .. } => A11yError::UnknownId(element),
        other => A11yError::Backend(other.to_string()),
    }
}

fn bounds(e: &Element) -> Option<Bounds> {
    e.data().bounds.map(|r| Bounds {
        x: r.x,
        y: r.y,
        w: i32::try_from(r.width).unwrap_or(i32::MAX),
        h: i32::try_from(r.height).unwrap_or(i32::MAX),
    })
}

impl A11yBackend for Xa11yBackend {
    fn windows(&self) -> Result<Vec<RawWindow>, A11yError> {
        let apps = App::list().map_err(map_err)?;
        let mut cache = self.cache();
        *cache = Cache::default();
        let mut out = Vec::new();
        for app in apps {
            let app_name = app.data.name.clone().unwrap_or_default();
            let windows = match app.windows() {
                Ok(w) => w,
                // An app that does not expose windows is skipped, not fatal.
                Err(_) => continue,
            };
            for w in windows {
                let d = w.data();
                let raw = RawWindow {
                    handle: String::new(),
                    title: d.name.clone().unwrap_or_default(),
                    app: app_name.clone(),
                    pid: d.pid.or(app.data.pid),
                    bounds: bounds(&w),
                    focused: d.states.focused || d.states.active,
                    state: if d.states.minimized == Some(true) {
                        "minimized".into()
                    } else if d.states.maximized == Some(true) {
                        "maximized".into()
                    } else {
                        String::new()
                    },
                };
                let handle = cache.add("w", w);
                out.push(RawWindow { handle, ..raw });
            }
        }
        Ok(out)
    }

    fn window_roots(&self, window: &str) -> Result<Vec<String>, A11yError> {
        let el = self
            .cache()
            .elements
            .get(window)
            .cloned()
            .ok_or_else(|| A11yError::UnknownId(window.into()))?;
        let children = el.children().map_err(map_err)?;
        let mut cache = self.cache();
        Ok(children.into_iter().map(|c| cache.add("n", c)).collect())
    }

    fn node(&self, handle: &str) -> Result<RawNode, A11yError> {
        let el = self
            .cache()
            .elements
            .get(handle)
            .cloned()
            .ok_or_else(|| A11yError::UnknownId(handle.into()))?;
        let children = el.children().map_err(map_err)?;
        let d = el.data();
        let s = &d.states;
        let mut states = Vec::new();
        for (on, name) in [
            (s.enabled, "enabled"),
            (s.visible, "visible"),
            (s.focused, "focused"),
            (s.active, "active"),
            (s.selected, "selected"),
            (s.editable, "editable"),
            (s.focusable, "focusable"),
            (s.modal, "modal"),
            (s.busy, "busy"),
            (s.required, "required"),
        ] {
            if on {
                states.push(name.to_string());
            }
        }
        let mut attrs = BTreeMap::new();
        {
            // Everything else a selector can name, spelled as xa11y's own matcher reads it.
            let mut put = |k: &str, v: Option<String>| {
                if let Some(v) = v {
                    attrs.insert(k.to_string(), v);
                }
            };
            let n = |v: Option<u32>| v.map(|n| n.to_string());
            put("expanded", s.expanded.map(|b| b.to_string()));
            put("minimized", s.minimized.map(|b| b.to_string()));
            put("maximized", s.maximized.map(|b| b.to_string()));
            put("fullscreen", s.fullscreen.map(|b| b.to_string()));
            put(
                "checked",
                s.checked.map(|c| {
                    match c {
                        xa11y::Toggled::On => "on",
                        xa11y::Toggled::Off => "off",
                        xa11y::Toggled::Mixed => "mixed",
                    }
                    .to_string()
                }),
            );
            put(
                "hidden_reason",
                s.hidden_reason.map(|r| r.to_snake_case().to_string()),
            );
            put("description", d.description.clone());
            put("web_role", d.web_role.clone());
            put("url", d.link_url.clone());
            put("heading_level", n(d.heading_level));
            put(
                "row",
                n(d.cell
                    .and_then(|c| c.row)
                    .or_else(|| d.table_row.and_then(|r| r.index))),
            );
            put("column", n(d.cell.and_then(|c| c.column)));
            put("row_span", n(d.cell.and_then(|c| c.row_span)));
            put("column_span", n(d.cell.and_then(|c| c.column_span)));
            put("index", n(d.collection.and_then(|c| c.index)));
            put(
                "size",
                d.collection.and_then(|c| c.size).map(|c| c.to_string()),
            );
            put("depth", n(d.collection.and_then(|c| c.depth)));
            put(
                "row_count",
                d.table.and_then(|t| t.row_count).map(|c| c.to_string()),
            );
            put(
                "column_count",
                d.table.and_then(|t| t.column_count).map(|c| c.to_string()),
            );
            put(
                "header",
                d.cell
                    .and_then(|c| c.header())
                    .map(|h| h.to_snake_case().to_string()),
            );
            put(
                "landmark_type",
                d.landmark_type.map(|l| l.to_snake_case().to_string()),
            );
            put(
                "live",
                d.live_region
                    .as_ref()
                    .and_then(|l| l.politeness)
                    .map(|p| p.to_snake_case().to_string()),
            );
        }
        let mut cache = self.cache();
        Ok(RawNode {
            role: d.role.to_snake_case().to_string(),
            name: d.name.clone().unwrap_or_default(),
            value: d.value.clone(),
            states,
            attrs,
            actions: d.actions.clone(),
            bounds: bounds(&el),
            text: None,
            children: children.into_iter().map(|c| cache.add("n", c)).collect(),
            password: s.password,
        })
    }
}
