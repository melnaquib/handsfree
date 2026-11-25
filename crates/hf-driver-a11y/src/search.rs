//! Selector search: the string goes to xa11y unchanged (parsing, matching, per-segment `:nth`, errors).

use std::sync::Arc;

use serde::Serialize;
use xa11y::{Element, Locator};

use crate::driver::A11yDriver;
use crate::error::A11yError;
use crate::id::WindowId;
use crate::limits::{Caps, Limits};
use crate::model::{Field, Fields, NodeInfo};
use crate::shape::{node_info, read_text, shape};

/// Result of a listing. Nothing is cut silently: `truncated` says a limit stopped the result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListResult {
    pub nodes: Vec<NodeInfo>,
    pub truncated: bool,
    /// The requested limits were above the hard caps and were reduced.
    pub clamped: bool,
    /// Nodes xa11y returned or captured, before the caps.
    pub total_seen: usize,
}

impl A11yDriver {
    /// Matches across the whole desktop, in document order. Starts a new snapshot generation.
    pub fn list_nodes(
        &self,
        selector: &str,
        limits: &Limits,
        fields: &Fields,
    ) -> Result<ListResult, A11yError> {
        let generation = self.begin_snapshot();
        let found = Locator::new(Arc::clone(self.provider()), None, selector).elements()?;
        Ok(self.finish_matches(generation, found, limits, fields))
    }

    /// Matches inside the given windows (ids of the current generation), in document order.
    pub fn list_window_nodes_matching(
        &self,
        windows: &[WindowId],
        selector: &str,
        limits: &Limits,
        fields: &Fields,
    ) -> Result<ListResult, A11yError> {
        let mut found = Vec::new();
        for w in windows {
            let el = self.lookup(&w.to_string(), w.generation, &w.handle)?;
            found.extend(
                Locator::new(
                    Arc::clone(self.provider()),
                    Some(el.data().clone()),
                    selector,
                )
                .elements()?,
            );
        }
        let generation = self.generation();
        Ok(self.finish_matches(generation, found, limits, fields))
    }

    /// Applies the node and byte caps, registers ids and shapes the records.
    fn finish_matches(
        &self,
        generation: u64,
        found: Vec<Element>,
        limits: &Limits,
        fields: &Fields,
    ) -> ListResult {
        let r = limits.resolve();
        let total_seen = found.len();
        let mut nodes = Vec::new();
        let mut bytes = 0;
        let mut truncated = false;
        for el in found {
            if nodes.len() >= r.nodes {
                truncated = true;
                break;
            }
            let text = if fields.has(Field::Text) {
                read_text(&el)
            } else {
                None
            };
            let handle = self.register(generation, 'n', el.clone());
            let mut info = shape(node_info(generation, &handle, el.data(), text), fields);
            info.children.clear();
            let len = serde_json::to_vec(&info).map_or(0, |v| v.len());
            if bytes + len > Caps::MAX_BYTES {
                truncated = true;
                break;
            }
            bytes += len;
            nodes.push(info);
        }
        ListResult {
            nodes,
            truncated,
            clamped: r.clamped,
            total_seen,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use xa11y::{ElementData, Role};

    use super::*;

    fn element(d: &A11yDriver, data: ElementData) -> Element {
        Element::new(data, Arc::clone(d.provider()))
    }

    /// The search path: a password node among the matches never gives out its value or text.
    #[test]
    fn password_through_the_search_path_is_redacted() {
        let d = A11yDriver::new(xa11y::mock::build_provider());
        let mut data = ElementData::for_role(Role::TextField);
        data.name = Some("Pin".into());
        data.value = Some("1234".into());
        data.states.password = true;
        let g = d.begin_snapshot();
        let r = d.finish_matches(
            g,
            vec![element(&d, data)],
            &Limits::default(),
            &Fields::all(),
        );
        assert_eq!(r.nodes[0].value.as_deref(), Some("[redacted]"));
        assert_eq!(r.nodes[0].text, None);
        assert!(!serde_json::to_string(&r.nodes).unwrap().contains("1234"));
    }

    /// The 256 KiB response cap applies to search results and says so.
    #[test]
    fn byte_cap_stops_a_large_search_result() {
        let d = A11yDriver::new(xa11y::mock::build_provider());
        let found: Vec<Element> = (0..200)
            .map(|i| {
                let mut data = ElementData::for_role(Role::Button);
                data.name = Some(format!("{i}{}", "x".repeat(2048)));
                element(&d, data)
            })
            .collect();
        let g = d.begin_snapshot();
        let r = d.finish_matches(g, found, &Limits::default(), &Fields::compact());
        assert!(r.truncated && !r.clamped);
        assert_eq!(r.total_seen, 200);
        assert!(r.nodes.len() < 200 && !r.nodes.is_empty());
        let size = serde_json::to_vec(&r.nodes).unwrap().len();
        assert!(size <= Caps::MAX_BYTES + r.nodes.len() + 2, "{size}");
    }
}
