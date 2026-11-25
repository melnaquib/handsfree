//! From xa11y element data to result records: field shaping and password redaction.

use xa11y::{Element, ElementData, Toggled};

use crate::driver::{bounds, A11yDriver, REDACTED};
use crate::error::A11yError;
use crate::id::NodeId;
use crate::model::{Field, Fields, NodeInfo};

/// Most text bytes returned for one node.
pub const TEXT_CAP: usize = 4096;

/// Names of the states that are on.
fn states(d: &ElementData) -> Vec<String> {
    let s = &d.states;
    let mut v = Vec::new();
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
        (s.expanded == Some(true), "expanded"),
        (s.checked == Some(Toggled::On), "checked"),
        (s.minimized == Some(true), "minimized"),
        (s.maximized == Some(true), "maximized"),
        (s.fullscreen == Some(true), "fullscreen"),
    ] {
        if on {
            v.push(name.to_string());
        }
    }
    v
}

/// Cuts text to [`TEXT_CAP`] bytes on a character boundary.
fn capped(mut text: String) -> String {
    if text.len() > TEXT_CAP {
        let mut end = TEXT_CAP;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}

/// The full record of a node. A password node never yields its value or text.
pub(crate) fn node_info(
    generation: u64,
    handle: &str,
    d: &ElementData,
    text: Option<String>,
) -> NodeInfo {
    let password = d.states.password;
    NodeInfo {
        id: NodeId::new(generation, handle),
        role: d.role.to_snake_case().to_string(),
        name: d.name.clone().unwrap_or_default(),
        value: if password {
            Some(REDACTED.to_string())
        } else {
            d.value.clone()
        },
        states: states(d),
        actions: d.actions.clone(),
        bounds: bounds(d),
        text: if password { None } else { text.map(capped) },
        children: Vec::new(),
    }
}

/// Removes the fields that were not asked for.
pub(crate) fn shape(mut n: NodeInfo, f: &Fields) -> NodeInfo {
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
    if !f.has(Field::Children) {
        n.children.clear();
    }
    n
}

/// Reads the text of an element that has a text interface; absence is not an error.
pub(crate) fn read_text(el: &Element) -> Option<String> {
    if el.data().states.password {
        return None;
    }
    el.text().read_all().ok()
}

impl A11yDriver {
    /// Info for the given nodes, one result per id. `verbose` returns every field. The record is
    /// the element's data as captured when the id was issued, after a check that it still exists;
    /// text is read live.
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
                let shown = id.to_string();
                let el = self.lookup(&shown, id.generation, &id.handle)?;
                el.check_alive()
                    .map_err(|_| A11yError::UnknownId(shown.clone()))?;
                let text = if fields.has(Field::Text) {
                    read_text(&el)
                } else {
                    None
                };
                Ok(shape(
                    node_info(id.generation, &id.handle, el.data(), text),
                    &fields,
                ))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use xa11y::Role;

    fn field(password: bool) -> ElementData {
        let mut d = ElementData::for_role(Role::TextField);
        d.name = Some("Pin".into());
        d.value = Some("1234".into());
        d.states.password = password;
        d
    }

    #[test]
    fn password_value_and_text_are_never_returned() {
        let n = node_info(1, "n1", &field(true), Some("1234".into()));
        assert_eq!(n.value.as_deref(), Some(REDACTED));
        assert_eq!(n.text, None);
        assert!(!serde_json::to_string(&n).unwrap().contains("1234"));
    }

    #[test]
    fn plain_field_keeps_value_and_text() {
        let n = node_info(1, "n1", &field(false), Some("abc".into()));
        assert_eq!(n.value.as_deref(), Some("1234"));
        assert_eq!(n.text.as_deref(), Some("abc"));
        assert_eq!(n.role, "text_field");
    }

    #[test]
    fn fields_remove_what_was_not_asked_for() {
        let n = node_info(1, "n1", &field(false), Some("abc".into()));
        let f = Fields::from_list(&["name"]).unwrap();
        let s = shape(n, &f);
        assert_eq!(s.name, "Pin");
        assert!(s.role.is_empty() && s.value.is_none() && s.text.is_none());
    }

    #[test]
    fn text_is_cut_on_a_char_boundary() {
        let long = "é".repeat(TEXT_CAP);
        let n = node_info(1, "n1", &field(false), Some(long));
        let t = n.text.unwrap();
        assert!(t.len() <= TEXT_CAP);
        assert!(t.chars().all(|c| c == 'é'));
    }

    #[test]
    fn states_list_names_what_is_on() {
        let mut d = ElementData::for_role(Role::CheckBox);
        d.states.enabled = true;
        d.states.checked = Some(Toggled::On);
        let n = node_info(1, "n1", &d, None);
        assert!(n.states.contains(&"enabled".to_string()));
        assert!(n.states.contains(&"checked".to_string()));
        assert!(!n.states.contains(&"focused".to_string()));
    }
}
