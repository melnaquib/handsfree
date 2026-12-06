//! The JSON form of a plan: [`PlanDef`], its body nodes, [`StepSpec`] and the positional
//! [`StepId`].
//!
//! These are data types only. A definition is **not loadable** into a [`crate::Plan`] yet: there
//! is no conversion, and nothing in the plan, run or MCP code reads these types. The method name
//! and arguments of a step ([`StepSpec::method`], [`StepSpec::args`]) are reference only.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use hf_core::Expr;
use schemars::{json_schema, JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use thiserror::Error;

/// The pattern a step id text matches: `3`, `3.2.1`, `3#2.1`.
pub const STEP_ID_PATTERN: &str = r"^[1-9][0-9]*(#[1-9][0-9]*)?(\.[1-9][0-9]*(#[1-9][0-9]*)?)*$";

/// Why a text is not a step id.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StepIdError {
    /// The text is empty.
    #[error("step id is empty")]
    Empty,
    /// A segment has no number: `1..2`, `1.`, `.1`, `#2`.
    #[error("step id `{0}` has an empty segment")]
    EmptySegment(String),
    /// A number is 0; numbers start at 1.
    #[error("step id `{0}` has a zero number (numbers start at 1)")]
    Zero(String),
    /// A number starts with 0: `01`.
    #[error("step id `{0}` has a number with a leading zero")]
    LeadingZero(String),
    /// A character other than a digit, `.` or `#`.
    #[error("step id `{0}` has a character that is not a digit, `.` or `#`")]
    BadChar(String),
    /// A pass suffix that is empty, zero, has a leading zero or is repeated.
    #[error("step id `{0}` has a bad pass suffix (`#` then a number from 1, once per segment)")]
    BadPass(String),
    /// A number does not fit in `u32`.
    #[error("step id `{0}` has a number that is too large")]
    TooLarge(String),
}

/// One segment of a [`StepId`]: the place among the siblings, and for a loop block the pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Segment {
    /// 1-based place among the siblings.
    pub number: u32,
    /// 1-based pass of a loop block this segment names, if any.
    pub pass: Option<u32>,
}

/// A positional, outline-style id assigned by the system: `3.2.1` is the first child of the
/// second child of the third node. The depth is the number of segments; the plan id is not part
/// of it. `3#2.1` is the first child of the second pass of block 3.
///
/// Text, JSON (a string) and [`FromStr`]/[`Display`](fmt::Display) agree; the JSON Schema is a
/// string with [`STEP_ID_PATTERN`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StepId(Vec<Segment>);

fn parse_number(text: &str, whole: &str, pass: bool) -> Result<u32, StepIdError> {
    let bad = |e: fn(String) -> StepIdError| e(whole.to_string());
    if text.is_empty() {
        return Err(bad(if pass {
            StepIdError::BadPass
        } else {
            StepIdError::EmptySegment
        }));
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad(if pass && text.contains('#') {
            StepIdError::BadPass
        } else {
            StepIdError::BadChar
        }));
    }
    if text.len() > 1 && text.starts_with('0') {
        return Err(bad(if pass {
            StepIdError::BadPass
        } else {
            StepIdError::LeadingZero
        }));
    }
    let n: u32 = text.parse().map_err(|_| bad(StepIdError::TooLarge))?;
    if n == 0 {
        return Err(bad(if pass {
            StepIdError::BadPass
        } else {
            StepIdError::Zero
        }));
    }
    Ok(n)
}

impl StepId {
    /// A top-level id: the `n`-th node of the plan.
    ///
    /// # Errors
    /// `Zero` when `n` is 0.
    pub fn top(n: u32) -> Result<Self, StepIdError> {
        if n == 0 {
            return Err(StepIdError::Zero("0".to_string()));
        }
        Ok(Self(vec![Segment {
            number: n,
            pass: None,
        }]))
    }

    /// The id of the `n`-th child of this node.
    ///
    /// # Errors
    /// `Zero` when `n` is 0.
    pub fn child(&self, n: u32) -> Result<Self, StepIdError> {
        if n == 0 {
            return Err(StepIdError::Zero(format!("{self}.0")));
        }
        let mut segments = self.0.clone();
        segments.push(Segment {
            number: n,
            pass: None,
        });
        Ok(Self(segments))
    }

    /// This id with pass `n` (from 1) on its last segment: `3` becomes `3#2`, so that
    /// `child(1)` of it is `3#2.1`. Replaces a pass already set.
    ///
    /// # Errors
    /// `BadPass` when `n` is 0.
    pub fn with_pass(&self, n: u32) -> Result<Self, StepIdError> {
        if n == 0 {
            return Err(StepIdError::BadPass(format!("{self}#0")));
        }
        let mut segments = self.0.clone();
        if let Some(last) = segments.last_mut() {
            last.pass = Some(n);
        }
        Ok(Self(segments))
    }

    /// The number of segments; a top-level node has depth 1.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.0.len()
    }

    /// The id of the node this one is a child of; `None` at depth 1.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        (self.0.len() > 1).then(|| Self(self.0[..self.0.len() - 1].to_vec()))
    }

    /// The segments, outermost first. Never empty.
    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        &self.0
    }
}

impl FromStr for StepId {
    type Err = StepIdError;

    fn from_str(s: &str) -> Result<Self, StepIdError> {
        if s.is_empty() {
            return Err(StepIdError::Empty);
        }
        let mut segments = Vec::new();
        for part in s.split('.') {
            let (number, pass) = match part.split_once('#') {
                Some((n, p)) => (n, Some(p)),
                None => (part, None),
            };
            let number = parse_number(number, s, false)?;
            let pass = pass.map(|p| parse_number(p, s, true)).transpose()?;
            segments.push(Segment { number, pass });
        }
        Ok(Self(segments))
    }
}

impl fmt::Display for StepId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, s) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(".")?;
            }
            write!(f, "{}", s.number)?;
            if let Some(p) = s.pass {
                write!(f, "#{p}")?;
            }
        }
        Ok(())
    }
}

impl Serialize for StepId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for StepId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for StepId {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "StepId".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "pattern": STEP_ID_PATTERN,
            "description": "Positional outline id: 3, 3.2.1, or 3#2.1 (first child of the second pass of block 3)."
        })
    }
}

/// Whether a plan asks the human before a step. A plan may only tighten: `inherit` takes what
/// the driver is configured with, `ask` asks for this step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Approval {
    /// Take the configured approval.
    #[default]
    Inherit,
    /// Ask before this step.
    Ask,
}

/// How dangerous a step is, lowest first (the derived order). A plan may only raise it.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Danger {
    /// No harm possible.
    #[default]
    Safe,
    /// Changes something that is easy to undo.
    Caution,
    /// Changes something that is hard to undo.
    Dangerous,
    /// Can cause lasting loss.
    Critical,
}

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// The settings of one plain step.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepSpec {
    /// A short human label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// What the step is for.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descr: String,
    /// Free notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Conditions that must hold before the step (`Expr`s of kind `bool`, scheme `cel`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pre_conds: Vec<Expr>,
    /// Conditions that must hold on what the step gave back (kind `bool`, scheme `cel`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub post_conds: Vec<Expr>,
    /// The tool the step names. Reference only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// The arguments for the tool, a JSON object. Reference only.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub args: Map<String, Value>,
    /// Ask the human before this step, or take the configured approval.
    #[serde(default, skip_serializing_if = "is_default")]
    pub approval: Approval,
    /// The step's danger; the plan may only raise it.
    #[serde(default, skip_serializing_if = "is_default")]
    pub danger: Danger,
    /// A failure only warns and the plan goes on.
    #[serde(default, skip_serializing_if = "is_default")]
    pub warn_on_fail: bool,
    /// How long the step may take, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// Argument name to the `Expr` that gives its value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args_overrides: BTreeMap<String, Expr>,
    /// The step that goes after this one, instead of the next in order. Not checked here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<StepId>,
    /// The step that goes when this one fails. Not checked here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_fail: Option<StepId>,
}

/// Nodes that go one after the other.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SequenceDef {
    /// A short human label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// What the block is for.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descr: String,
    /// The nodes, in order.
    #[serde(default)]
    pub steps: Vec<Node>,
}

/// Nodes that go again while the condition holds, up to `max_passes`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoopDef {
    /// A short human label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// What the block is for.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descr: String,
    /// CEL bool: go on while true. Absent: only `max_passes` stops it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cond: Option<Expr>,
    /// The most passes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_passes: Option<u32>,
    /// The nodes of one pass.
    #[serde(default)]
    pub body: Vec<Node>,
}

/// If the condition holds the `then` nodes go, otherwise the `else` nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BranchDef {
    /// A short human label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// What the block is for.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descr: String,
    /// CEL bool.
    pub cond: Expr,
    /// The nodes when the condition holds.
    #[serde(default)]
    pub then: Vec<Node>,
    /// The nodes when it does not.
    #[serde(default, rename = "else", skip_serializing_if = "Vec::is_empty")]
    pub else_: Vec<Node>,
}

/// One entry of a body, tagged in JSON by `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Node {
    /// A plain step.
    Step(StepSpec),
    /// Nodes one after the other.
    Sequence(SequenceDef),
    /// Nodes again and again.
    Loop(LoopDef),
    /// Nodes chosen by a condition.
    Branch(BranchDef),
}

impl Node {
    /// The children, in id order: a branch gives `then` and then `else`.
    #[must_use]
    pub fn children(&self) -> Vec<&Node> {
        match self {
            Node::Step(_) => Vec::new(),
            Node::Sequence(s) => s.steps.iter().collect(),
            Node::Loop(l) => l.body.iter().collect(),
            Node::Branch(b) => b.then.iter().chain(b.else_.iter()).collect(),
        }
    }
}

/// A plan as stored: not loadable into a [`crate::Plan`] yet.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanDef {
    /// The plan's id.
    pub id: String,
    /// The revision, growing each time the definition changes.
    pub rev: u64,
    /// A short human label.
    #[serde(default)]
    pub name: String,
    /// What the plan is for.
    #[serde(default)]
    pub descr: String,
    /// The top-level nodes, in order.
    #[serde(default)]
    pub steps: Vec<Node>,
}

impl PlanDef {
    /// Every node with its id, see [`assign_ids`].
    #[must_use]
    pub fn step_ids(&self) -> Vec<(StepId, &Node)> {
        assign_ids(self)
    }
}

/// Gives every node of the plan its positional id, in document order (a block before its
/// children). Top-level nodes are `1`, `2`, ..; children of `2` are `2.1`, `2.2`, ..; a branch
/// numbers its `then` nodes and then its `else` nodes as one run. Pass suffixes are never
/// assigned: a pass exists only while the plan runs.
#[must_use]
pub fn assign_ids(plan: &PlanDef) -> Vec<(StepId, &Node)> {
    fn walk<'a>(nodes: &[&'a Node], parent: Option<&StepId>, out: &mut Vec<(StepId, &'a Node)>) {
        for (i, node) in nodes.iter().enumerate() {
            let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
            let id = match parent {
                Some(p) => p.child(n),
                None => StepId::top(n),
            };
            // n is at least 1, so the id is always built.
            let Ok(id) = id else { continue };
            out.push((id.clone(), node));
            walk(&node.children(), Some(&id), out);
        }
    }
    let mut out = Vec::new();
    let top: Vec<&Node> = plan.steps.iter().collect();
    walk(&top, None, &mut out);
    out
}

#[cfg(test)]
#[path = "plan_def_tests.rs"]
mod tests;
