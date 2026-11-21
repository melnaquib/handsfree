//! The read operations, implemented over any [`A11yBackend`].
//!
//! Snapshot generations: [`A11yDriver::list_windows`] and [`A11yDriver::list_nodes`] start a new
//! generation. Ids issued earlier are rejected as stale. Listing the nodes of known windows stays
//! in the current generation.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::backend::{A11yBackend, RawNode, RawWindow};
use crate::error::A11yError;
use crate::filter::{MatchNode, Matcher, Selector};
use crate::id::{NodeId, WindowId};
use crate::limits::{Caps, Limits};
use crate::model::{Field, Fields, NodeInfo, WindowInfo};
use crate::selector::parse;

/// Shown instead of a password value.
pub const REDACTED: &str = "[redacted]";

/// Result of a listing. Nothing is cut silently: `truncated` says a limit stopped the walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListResult {
    pub nodes: Vec<NodeInfo>,
    pub truncated: bool,
    /// The requested limits were above the hard caps and were reduced.
    pub clamped: bool,
    /// Nodes visited, matched or not.
    pub total_seen: usize,
}

pub struct A11yDriver<B> {
    backend: B,
    generation: AtomicU64,
}

/// What a selector may see of a node (redacted for passwords).
struct Facts {
    role: String,
    name: String,
    value: Option<String>,
    text: Option<String>,
    states: Vec<String>,
    extra: BTreeMap<String, String>,
    password: bool,
}

impl Facts {
    fn of(n: &RawNode) -> Self {
        let (value, text) = if n.password {
            (Some(REDACTED.to_string()), None)
        } else {
            (n.value.clone(), n.text.clone())
        };
        Facts {
            role: n.role.clone(),
            name: n.name.clone(),
            value,
            text,
            states: n.states.clone(),
            extra: n.attrs.clone(),
            password: n.password,
        }
    }

    fn view(&self) -> MatchNode<'_> {
        MatchNode {
            role: &self.role,
            name: &self.name,
            value: self.value.as_deref(),
            text: self.text.as_deref(),
            states: &self.states,
            extra: &self.extra,
            password: self.password,
        }
    }
}

impl<B: A11yBackend> A11yDriver<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            generation: AtomicU64::new(1),
        }
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    fn bump(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn check(&self, id: &str, generation: u64) -> Result<(), A11yError> {
        let current = self.generation();
        if generation == current {
            Ok(())
        } else {
            Err(A11yError::StaleId {
                id: id.to_string(),
                generation,
                current,
            })
        }
    }

    /// All windows; starts a new snapshot generation.
    pub fn list_windows(&self) -> Result<Vec<WindowInfo>, A11yError> {
        let generation = self.bump();
        Ok(self
            .backend
            .windows()?
            .into_iter()
            .map(|w| window_info(generation, w))
            .collect())
    }

    /// Info for the given windows, one result per id.
    pub fn window_infos(&self, ids: &[WindowId]) -> Vec<Result<WindowInfo, A11yError>> {
        let windows = self.backend.windows();
        ids.iter()
            .map(|id| {
                self.check(&id.to_string(), id.generation)?;
                let all = windows.clone()?;
                all.into_iter()
                    .find(|w| w.handle == id.handle)
                    .map(|w| window_info(id.generation, w))
                    .ok_or_else(|| A11yError::UnknownId(id.to_string()))
            })
            .collect()
    }

    /// Info for the given nodes, one result per id. `verbose` returns every field.
    pub fn node_infos(
        &self,
        ids: &[NodeId],
        fields: &Fields,
        verbose: bool,
    ) -> Vec<Result<NodeInfo, A11yError>> {
        let fields = if verbose {
            Fields::all()
        } else {
            fields.clone()
        };
        ids.iter()
            .map(|id| {
                self.check(&id.to_string(), id.generation)?;
                let raw = self.backend.node(&id.handle).map_err(|e| match e {
                    A11yError::UnknownId(_) => A11yError::UnknownId(id.to_string()),
                    other => other,
                })?;
                Ok(shape(node_info(id.generation, &id.handle, &raw), &fields))
            })
            .collect()
    }

    /// Nodes of the given windows (ids from the current generation). Without a selector the
    /// result is a tree; with one it is a flat list of matches in document order.
    pub fn list_window_nodes(
        &self,
        windows: &[WindowId],
        limits: &Limits,
        fields: &Fields,
        selector: Option<&Selector>,
    ) -> Result<ListResult, A11yError> {
        for w in windows {
            self.check(&w.to_string(), w.generation)?;
        }
        let all = self.backend.windows()?;
        let mut walk = Walk::new(self, self.generation(), limits, fields, selector);
        for w in windows {
            let win = all
                .iter()
                .find(|x| x.handle == w.handle)
                .ok_or_else(|| A11yError::UnknownId(w.to_string()))?;
            walk.window(win)?;
            if walk.stop {
                break;
            }
        }
        Ok(walk.finish())
    }

    /// Matches across the whole desktop; starts a new snapshot generation.
    pub fn list_nodes(
        &self,
        selector: &Selector,
        limits: &Limits,
        fields: &Fields,
    ) -> Result<ListResult, A11yError> {
        let generation = self.bump();
        let windows = self.backend.windows()?;
        let mut walk = Walk::new(self, generation, limits, fields, Some(selector));
        for win in &windows {
            walk.window(win)?;
            if walk.stop {
                break;
            }
        }
        Ok(walk.finish())
    }

    /// Like [`Self::list_nodes`] with a selector string.
    pub fn list_nodes_str(
        &self,
        selector: &str,
        limits: &Limits,
        fields: &Fields,
    ) -> Result<ListResult, A11yError> {
        let sel = parse(selector)?;
        self.list_nodes(&sel, limits, fields)
    }
}

fn window_info(generation: u64, w: RawWindow) -> WindowInfo {
    WindowInfo {
        id: WindowId::new(generation, w.handle),
        title: w.title,
        app: w.app,
        pid: w.pid,
        bounds: w.bounds,
        focused: w.focused,
        state: w.state,
    }
}

fn node_info(generation: u64, handle: &str, n: &RawNode) -> NodeInfo {
    let (value, text) = if n.password {
        (Some(REDACTED.to_string()), None)
    } else {
        (n.value.clone(), n.text.clone())
    };
    NodeInfo {
        id: NodeId::new(generation, handle),
        role: n.role.clone(),
        name: n.name.clone(),
        value,
        states: n.states.clone(),
        actions: n.actions.clone(),
        bounds: n.bounds,
        text,
        children: Vec::new(),
    }
}

fn shape(mut n: NodeInfo, f: &Fields) -> NodeInfo {
    if !f.has(Field::Role) {
        n.role.clear();
    }
    if !f.has(Field::Name) {
        n.name.clear();
    }
    if !f.has(Field::Value) {
        n.value = None;
    }
    if !f.has(Field::States) {
        n.states.clear();
    }
    if !f.has(Field::Actions) {
        n.actions.clear();
    }
    if !f.has(Field::Bounds) {
        n.bounds = None;
    }
    if !f.has(Field::Text) {
        n.text = None;
    }
    n
}

struct Walk<'a, B> {
    drv: &'a A11yDriver<B>,
    generation: u64,
    fields: &'a Fields,
    max_depth: usize,
    max_nodes: usize,
    clamped: bool,
    matcher: Option<Matcher<'a>>,
    bytes: usize,
    seen: usize,
    kept: usize,
    truncated: bool,
    stop: bool,
    out: Vec<NodeInfo>,
}

impl<'a, B: A11yBackend> Walk<'a, B> {
    fn new(
        drv: &'a A11yDriver<B>,
        generation: u64,
        limits: &Limits,
        fields: &'a Fields,
        selector: Option<&'a Selector>,
    ) -> Self {
        let r = limits.resolve();
        Walk {
            drv,
            generation,
            fields,
            max_depth: r.depth,
            max_nodes: r.nodes,
            clamped: r.clamped,
            matcher: selector.map(Selector::matcher),
            bytes: 0,
            seen: 0,
            kept: 0,
            truncated: false,
            stop: false,
            out: Vec::new(),
        }
    }

    fn finish(self) -> ListResult {
        ListResult {
            nodes: self.out,
            truncated: self.truncated,
            clamped: self.clamped,
            total_seen: self.seen,
        }
    }

    fn window(&mut self, win: &RawWindow) -> Result<(), A11yError> {
        let roots = self.drv.backend.window_roots(&win.handle)?;
        let mut path = vec![Facts {
            role: "window".into(),
            name: win.title.clone(),
            value: None,
            text: None,
            states: if win.focused {
                vec!["focused".to_string()]
            } else {
                Vec::new()
            },
            extra: match win.state.as_str() {
                s @ ("minimized" | "maximized" | "fullscreen") => {
                    BTreeMap::from([(s.to_string(), "true".to_string())])
                }
                _ => BTreeMap::new(),
            },
            password: false,
        }];
        for root in roots {
            if self.stop {
                break;
            }
            if let Some(node) = self.visit(&root, 1, &mut path)? {
                self.out.push(node);
            }
        }
        Ok(())
    }

    /// Visits one node. Tree mode returns the node with its children; filter mode pushes matches
    /// into `out` and returns `None`.
    fn visit(
        &mut self,
        handle: &str,
        depth: usize,
        path: &mut Vec<Facts>,
    ) -> Result<Option<NodeInfo>, A11yError> {
        if self.stop {
            return Ok(None);
        }
        let limit = if self.matcher.is_some() {
            Caps::MAX_VISIT
        } else {
            self.max_nodes
        };
        if self.seen >= limit {
            self.truncated = true;
            self.stop = true;
            return Ok(None);
        }
        let raw = match self.drv.backend.node(handle) {
            Ok(n) => n,
            // The node vanished while walking: skip it.
            Err(A11yError::UnknownId(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        self.seen += 1;
        let facts = Facts::of(&raw);
        path.push(facts);
        let selected = match &mut self.matcher {
            Some(m) => {
                let views: Vec<MatchNode<'_>> = path.iter().map(Facts::view).collect();
                m.accept(&views)
            }
            None => true,
        };
        let mut info = shape(node_info(self.generation, handle, &raw), self.fields);
        let tree_mode = self.matcher.is_none();
        let mut keep = selected;
        if keep {
            let len = serde_json::to_vec(&info).map_or(0, |v| v.len());
            if self.bytes + len > Caps::MAX_BYTES || (!tree_mode && self.kept >= self.max_nodes) {
                self.truncated = true;
                self.stop = true;
                keep = false;
            } else {
                self.bytes += len;
                self.kept += 1;
            }
        }
        if depth >= self.max_depth && !raw.children.is_empty() {
            self.truncated = true;
        } else if !self.stop {
            for child in &raw.children {
                if let Some(c) = self.visit(child, depth + 1, path)? {
                    info.children.push(c);
                }
                if self.stop {
                    break;
                }
            }
        }
        path.pop();
        if !tree_mode {
            if keep {
                info.children.clear();
                self.out.push(info);
            }
            return Ok(None);
        }
        if !self.fields.has(Field::Children) {
            info.children.clear();
        }
        Ok(if keep { Some(info) } else { None })
    }
}
