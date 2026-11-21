//! Result records. Serialization is compact: empty fields are omitted.

use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::id::{NodeId, WindowId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowInfo {
    pub id: WindowId,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub app: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub focused: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeInfo {
    pub id: NodeId,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<NodeInfo>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A node field a caller can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Id,
    Role,
    Name,
    Value,
    States,
    Actions,
    Bounds,
    Text,
    Children,
}

impl FromStr for Field {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Ok(match s {
            "id" => Field::Id,
            "role" => Field::Role,
            "name" => Field::Name,
            "value" => Field::Value,
            "states" => Field::States,
            "actions" => Field::Actions,
            "bounds" => Field::Bounds,
            "text" => Field::Text,
            "children" => Field::Children,
            other => return Err(format!("unknown field: {other}")),
        })
    }
}

/// A set of fields; the id is always kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fields(Vec<Field>);

impl Fields {
    pub fn all() -> Self {
        Fields(vec![
            Field::Id,
            Field::Role,
            Field::Name,
            Field::Value,
            Field::States,
            Field::Actions,
            Field::Bounds,
            Field::Text,
            Field::Children,
        ])
    }

    /// Default compact set: id, role, name, value, states, children.
    pub fn compact() -> Self {
        Fields(vec![
            Field::Id,
            Field::Role,
            Field::Name,
            Field::Value,
            Field::States,
            Field::Children,
        ])
    }

    pub fn from_list(names: &[&str]) -> Result<Self, String> {
        let mut v = Vec::new();
        for n in names {
            v.push(n.parse::<Field>()?);
        }
        Ok(Fields(v))
    }

    pub fn has(&self, f: Field) -> bool {
        f == Field::Id || self.0.contains(&f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_serialization_omits_empty() {
        let n = NodeInfo {
            id: NodeId::new(1, "n1"),
            role: "button".into(),
            name: String::new(),
            value: None,
            states: vec![],
            actions: vec![],
            bounds: None,
            text: None,
            children: vec![],
        };
        let json = serde_json::to_string(&n).unwrap();
        assert_eq!(json, r#"{"id":"g1:n1","role":"button"}"#);
    }

    #[test]
    fn fields_parse() {
        let f = Fields::from_list(&["name", "role"]).unwrap();
        assert!(f.has(Field::Name) && f.has(Field::Id) && !f.has(Field::Bounds));
        assert!(Fields::from_list(&["nope"]).is_err());
    }
}
