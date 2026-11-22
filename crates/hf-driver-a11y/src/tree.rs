//! Bounded tree listing. xa11y's capture walks the tree and applies the depth and node limits;
//! this layer maps the pre-order capture to nested records, issues ids and applies the byte cap.

use xa11y::capture::{Capture, CaptureOptions};

use crate::driver::A11yDriver;
use crate::error::A11yError;
use crate::id::WindowId;
use crate::limits::{Caps, Limits};
use crate::model::{Field, Fields, NodeInfo};
use crate::search::ListResult;
use crate::shape::{node_info, shape};

struct Budget {
    bytes: usize,
    truncated: bool,
}

impl A11yDriver {
    /// The nodes of the given windows (ids of the current generation). Without a selector the
    /// result is one tree per window with the window as its root; `depth` counts levels below the
    /// window. With a selector it is a flat list of matches, found by xa11y, in document order.
    pub fn list_window_nodes(
        &self,
        windows: &[WindowId],
        limits: &Limits,
        fields: &Fields,
        selector: Option<&str>,
    ) -> Result<ListResult, A11yError> {
        if let Some(sel) = selector {
            return self.list_window_nodes_matching(windows, sel, limits, fields);
        }
        let r = limits.resolve();
        let generation = self.generation();
        let mut roots = Vec::new();
        for w in windows {
            roots.push(self.lookup(&w.to_string(), w.generation, &w.handle)?);
        }
        let mut budget = Budget {
            bytes: 0,
            truncated: false,
        };
        let mut remaining = r.nodes;
        let mut total_seen = 0;
        let mut nodes = Vec::new();
        for el in roots {
            if remaining == 0 {
                budget.truncated = true;
                break;
            }
            let options = CaptureOptions::new()
                .max_depth(r.depth)
                .max_nodes(remaining)
                .text(fields.has(Field::Text));
            let capture = el.capture(&options)?;
            total_seen += capture.nodes.len();
            remaining = remaining.saturating_sub(capture.nodes.len());
            // xa11y also flags a childless node at `max_depth`: a safe false positive for `truncated`.
            budget.truncated |= capture.truncated.any();
            if let Some(tree) = self.build(generation, &capture, 0, fields, &mut budget) {
                nodes.push(tree);
            }
        }
        Ok(ListResult {
            nodes,
            truncated: budget.truncated,
            clamped: r.clamped,
            total_seen,
        })
    }

    /// Nested record of capture node `index`; `None` when the byte cap stops it.
    fn build(
        &self,
        generation: u64,
        capture: &Capture,
        index: usize,
        fields: &Fields,
        budget: &mut Budget,
    ) -> Option<NodeInfo> {
        let c = capture.nodes.get(index)?;
        let handle = self.register(generation, 'n', c.element.clone());
        let text = c.text.as_ref().map(|t| t.content.clone());
        let mut info = shape(
            node_info(generation, &handle, c.element.data(), text),
            fields,
        );
        let len = serde_json::to_vec(&info).map_or(0, |v| v.len());
        if budget.bytes + len > Caps::MAX_BYTES {
            budget.truncated = true;
            return None;
        }
        budget.bytes += len;
        if fields.has(Field::Children) {
            for child in &c.children {
                match self.build(generation, capture, *child, fields, budget) {
                    Some(n) => info.children.push(n),
                    None => break,
                }
            }
        }
        Some(info)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use std::sync::Arc;

    use xa11y::{Element, ElementData, Locator, Provider, Role};

    use super::*;

    /// A tree path with a password node in it: neither its value nor its text may come out.
    #[test]
    fn password_through_the_tree_path_is_redacted() {
        let p: Arc<dyn Provider> = xa11y::mock::build_provider();
        let d = A11yDriver::new(Arc::clone(&p));
        let win = Locator::new(Arc::clone(&p), None, "window")
            .elements()
            .unwrap()
            .remove(0);
        let options = CaptureOptions::new().max_depth(4).max_nodes(100).text(true);
        let mut capture = win.capture(&options).unwrap();
        let k = capture
            .nodes
            .iter()
            .position(|n| n.element.data().role == Role::TextField)
            .unwrap();
        let mut data = ElementData::for_role(Role::TextField);
        data.name = Some("Pin".into());
        data.value = Some("1234".into());
        data.states.password = true;
        capture.nodes[k].element = Element::new(data, Arc::clone(&p));
        let mut budget = Budget {
            bytes: 0,
            truncated: false,
        };
        let tree = d
            .build(d.generation(), &capture, 0, &Fields::all(), &mut budget)
            .unwrap();
        let json = serde_json::to_string(&tree).unwrap();
        assert!(json.contains("[redacted]"), "{json}");
        assert!(!json.contains("1234") && !json.contains("hello"), "{json}");
    }
}
