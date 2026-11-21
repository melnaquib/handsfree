//! In-memory backend for tests and docs.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::backend::{A11yBackend, RawNode, RawWindow};
use crate::error::A11yError;

#[derive(Default)]
struct State {
    windows: Vec<RawWindow>,
    roots: HashMap<String, Vec<String>>,
    nodes: HashMap<String, RawNode>,
    next: u32,
    unavailable: bool,
    reads: u64,
}

/// A fake desktop built with [`FakeBackend::add_window`] and [`FakeBackend::add_node`].
#[derive(Default)]
pub struct FakeBackend {
    state: Mutex<State>,
}

impl FakeBackend {
    pub fn new() -> Self {
        Self::default()
    }

    /// A backend whose every call fails with `Unavailable`.
    pub fn unavailable() -> Self {
        let b = Self::new();
        if let Ok(mut s) = b.state.lock() {
            s.unavailable = true;
        }
        b
    }

    /// Add a window; returns its handle (`w1`, `w2`, ...).
    pub fn add_window(&self, title: &str, app: &str) -> String {
        let mut s = self.lock();
        s.next += 1;
        let handle = format!("w{}", s.next);
        let first = s.windows.is_empty();
        let pid = 100 + s.next;
        s.windows.push(RawWindow {
            handle: handle.clone(),
            title: title.into(),
            app: app.into(),
            pid: Some(pid),
            focused: first,
            ..RawWindow::default()
        });
        s.roots.insert(handle.clone(), Vec::new());
        handle
    }

    /// Add a node under `parent` (a window handle adds a top-level node; a node handle adds a child).
    pub fn add_node(&self, parent: &str, role: &str, name: &str) -> String {
        self.add_node_with(
            parent,
            RawNode {
                role: role.into(),
                name: name.into(),
                ..RawNode::default()
            },
        )
    }

    pub fn add_node_with(&self, parent: &str, node: RawNode) -> String {
        let mut s = self.lock();
        s.next += 1;
        let handle = format!("n{}", s.next);
        s.nodes.insert(handle.clone(), node);
        if let Some(roots) = s.roots.get_mut(parent) {
            roots.push(handle.clone());
        } else if let Some(p) = s.nodes.get_mut(parent) {
            p.children.push(handle.clone());
        }
        handle
    }

    /// Simulate a window or node disappearing.
    pub fn remove(&self, handle: &str) {
        let mut s = self.lock();
        s.nodes.remove(handle);
        s.windows.retain(|w| w.handle != handle);
        s.roots.remove(handle);
    }

    /// Number of read calls made so far.
    pub fn reads(&self) -> u64 {
        self.lock().reads
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn begin(&self) -> Result<std::sync::MutexGuard<'_, State>, A11yError> {
        let mut s = self.lock();
        s.reads += 1;
        if s.unavailable {
            return Err(A11yError::Unavailable("fake backend unavailable".into()));
        }
        Ok(s)
    }
}

impl A11yBackend for FakeBackend {
    fn windows(&self) -> Result<Vec<RawWindow>, A11yError> {
        Ok(self.begin()?.windows.clone())
    }

    fn window_roots(&self, window: &str) -> Result<Vec<String>, A11yError> {
        self.begin()?
            .roots
            .get(window)
            .cloned()
            .ok_or_else(|| A11yError::UnknownId(window.into()))
    }

    fn node(&self, handle: &str) -> Result<RawNode, A11yError> {
        self.begin()?
            .nodes
            .get(handle)
            .cloned()
            .ok_or_else(|| A11yError::UnknownId(handle.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_reads_a_tree() {
        let b = FakeBackend::new();
        let w = b.add_window("Doc", "editor");
        let g = b.add_node(&w, "group", "tools");
        let ok = b.add_node(&g, "button", "OK");
        assert_eq!(b.windows().unwrap().len(), 1);
        assert_eq!(b.window_roots(&w).unwrap(), vec![g.clone()]);
        assert_eq!(b.node(&g).unwrap().children, vec![ok.clone()]);
        assert_eq!(b.node(&ok).unwrap().name, "OK");
    }

    #[test]
    fn removed_and_unknown_handles() {
        let b = FakeBackend::new();
        let w = b.add_window("Doc", "editor");
        let n = b.add_node(&w, "button", "OK");
        b.remove(&n);
        assert_eq!(b.node(&n), Err(A11yError::UnknownId(n)));
        assert!(b.window_roots("nope").is_err());
    }

    #[test]
    fn unavailable_fails_every_call() {
        let b = FakeBackend::unavailable();
        assert!(matches!(b.windows(), Err(A11yError::Unavailable(_))));
        assert!(matches!(b.node("n1"), Err(A11yError::Unavailable(_))));
    }
}
