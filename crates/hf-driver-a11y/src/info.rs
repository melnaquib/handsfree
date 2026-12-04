//! From xa11y element data to result records. A password element never yields its value.

use schemars::JsonSchema;
use serde::Serialize;
use xa11y::capture::Capture;
use xa11y::{ElementData, Toggled};

/// Shown instead of a password value.
pub const REDACTED: &str = "[redacted]";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// One node: what it is, what it shows and what can be done with it.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct NodeInfo {
    pub role: String,
    pub name: String,
    pub value: Option<String>,
    /// Names of the states that are on.
    pub states: Vec<String>,
    /// Accessibility actions the node offers.
    pub actions: Vec<String>,
    pub bounds: Option<Bounds>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<NodeInfo>,
}

/// One top-level window.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct WindowInfo {
    pub title: String,
    pub pid: Option<u32>,
    pub bounds: Option<Bounds>,
    pub focused: bool,
    /// `minimized`, `maximized`, `fullscreen` or empty.
    pub state: String,
}

fn bounds(d: &ElementData) -> Option<Bounds> {
    d.bounds.map(|r| Bounds {
        x: r.x,
        y: r.y,
        w: i32::try_from(r.width).unwrap_or(i32::MAX),
        h: i32::try_from(r.height).unwrap_or(i32::MAX),
    })
}

fn states(d: &ElementData) -> Vec<String> {
    let s = &d.states;
    [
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
        (s.expanded == Some(true), "expanded"),
        (s.checked == Some(Toggled::On), "checked"),
        (s.minimized == Some(true), "minimized"),
        (s.maximized == Some(true), "maximized"),
        (s.fullscreen == Some(true), "fullscreen"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, name)| name.to_string())
    .collect()
}

impl NodeInfo {
    pub fn of(d: &ElementData) -> Self {
        Self {
            role: d.role.to_snake_case().to_string(),
            name: d.name.clone().unwrap_or_default(),
            value: if d.states.password {
                Some(REDACTED.to_string())
            } else {
                d.value.clone()
            },
            states: states(d),
            actions: d.actions.clone(),
            bounds: bounds(d),
            children: Vec::new(),
        }
    }

    /// The node at `index` of a capture (pre-order), with its descendants.
    pub fn from_capture(capture: &Capture, index: usize) -> Option<Self> {
        let node = capture.nodes.get(index)?;
        let mut info = Self::of(node.element.data());
        info.children = node
            .children
            .iter()
            .filter_map(|child| Self::from_capture(capture, *child))
            .collect();
        Some(info)
    }
}

impl WindowInfo {
    pub fn of(d: &ElementData, pid: Option<u32>) -> Self {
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
        Self {
            title: d.name.clone().unwrap_or_default(),
            pid,
            bounds: bounds(d),
            focused: s.focused || s.active,
            state: state.to_string(),
        }
    }
}
