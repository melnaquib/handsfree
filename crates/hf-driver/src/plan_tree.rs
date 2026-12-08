//! The body of a [`crate::SequencePlan`]: the tree of [`Node`]s, [`StepSpec`] and the positional
//! [`StepId`]. The plan itself, the JSON document and the runnable plan in one, is in `plan.rs`.
//!
//! The method name and arguments of a step ([`StepSpec::method`], [`StepSpec::args`]) are
//! reference only: nothing here runs a step.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use hf_core::Expr;
use schemars::{json_schema, JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use thiserror::Error;

/// The pattern a step id text matches: `3`, `3,2,1`, `3#2,1`, `4-1,2`.
pub const STEP_ID_PATTERN: &str =
    r"^[1-9][0-9]*(#[1-9][0-9]*)?(-[1-9][0-9]*)?(,[1-9][0-9]*(#[1-9][0-9]*)?(-[1-9][0-9]*)?)*$";

/// Why a text is not a step id.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StepIdError {
    /// The text is empty.
    #[error("step id is empty")]
    Empty,
    /// A segment has no number: `1,,2`, `1,`, `,1`, `#2`.
    #[error("step id `{0}` has an empty segment")]
    EmptySegment(String),
    /// A number is 0; numbers start at 1.
    #[error("step id `{0}` has a zero number (numbers start at 1)")]
    Zero(String),
    /// A number starts with 0: `01`.
    #[error("step id `{0}` has a number with a leading zero")]
    LeadingZero(String),
    /// A character other than a digit, `,`, `#` or `-`.
    #[error("step id `{0}` has a character that is not a digit, `,`, `#` or `-`")]
    BadChar(String),
    /// A pass suffix that is empty, zero, has a leading zero or is repeated.
    #[error("step id `{0}` has a bad pass suffix (`#` then a number from 1, once per segment)")]
    BadPass(String),
    /// A branch suffix that is empty, zero, has a leading zero or is repeated.
    #[error("step id `{0}` has a bad branch suffix (`-` then a number from 1, once per segment)")]
    BadBranch(String),
    /// A number does not fit in `u32`.
    #[error("step id `{0}` has a number that is too large")]
    TooLarge(String),
}

/// One segment of a [`StepId`]: the place among the siblings, for a loop block the pass, and for a
/// branch block the branch the children are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Segment {
    /// 1-based place among the siblings.
    pub number: u32,
    /// 1-based pass of a loop block this segment names, if any.
    pub pass: Option<u32>,
    /// 1-based branch of a branch block this segment names, if any: `4-2,1` is the first child
    /// of the second branch of node 4. Branch 0 is reserved.
    pub branch: Option<u32>,
}

#[doc = include_str!("../docs/plan/step_ids.md")]
#[doc = ""]
/// Text, JSON (a string) and [`FromStr`]/[`Display`](fmt::Display) agree; the JSON Schema is a
/// string with [`STEP_ID_PATTERN`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StepId(Vec<Segment>);

/// What a number in an id text is, for the error it can give.
#[derive(Clone, Copy)]
enum Part {
    Number,
    Pass,
    Branch,
}

fn parse_number(text: &str, whole: &str, part: Part) -> Result<u32, StepIdError> {
    let bad = |number: fn(String) -> StepIdError, pass: fn(String) -> StepIdError| match part {
        Part::Number => number(whole.to_string()),
        Part::Pass => StepIdError::BadPass(whole.to_string()),
        Part::Branch => {
            let _ = pass;
            StepIdError::BadBranch(whole.to_string())
        }
    };
    if text.is_empty() {
        return Err(bad(StepIdError::EmptySegment, StepIdError::BadPass));
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(match part {
            Part::Number => StepIdError::BadChar(whole.to_string()),
            Part::Pass if text.contains('#') => StepIdError::BadPass(whole.to_string()),
            Part::Branch if text.contains('-') => StepIdError::BadBranch(whole.to_string()),
            Part::Pass | Part::Branch if text.contains(['#', '-']) => {
                StepIdError::BadChar(whole.to_string())
            }
            Part::Pass => StepIdError::BadPass(whole.to_string()),
            Part::Branch => StepIdError::BadBranch(whole.to_string()),
        });
    }
    if text.len() > 1 && text.starts_with('0') {
        return Err(bad(StepIdError::LeadingZero, StepIdError::BadPass));
    }
    let n: u32 = text
        .parse()
        .map_err(|_| StepIdError::TooLarge(whole.to_string()))?;
    if n == 0 {
        return Err(bad(StepIdError::Zero, StepIdError::BadPass));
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
            branch: None,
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
            branch: None,
        });
        Ok(Self(segments))
    }

    /// This id with branch `n` (from 1) on its last segment: `4` becomes `4-2`, so that
    /// `child(1)` of it is `4-2,1`. Replaces a branch already set.
    ///
    /// # Errors
    /// `BadBranch` when `n` is 0 (branch 0 is reserved).
    pub fn with_branch(&self, n: u32) -> Result<Self, StepIdError> {
        if n == 0 {
            return Err(StepIdError::BadBranch(format!("{self}-0")));
        }
        let mut segments = self.0.clone();
        if let Some(last) = segments.last_mut() {
            last.branch = Some(n);
        }
        Ok(Self(segments))
    }

    /// This id with pass `n` (from 1) on its last segment: `3` becomes `3#2`, so that
    /// `child(1)` of it is `3#2,1`. Replaces a pass already set.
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

    /// The node at `depth` (1 is the top-level node this id is under): the first `depth` segments,
    /// the last without its branch. For `4-2,1`, depth 1 is `4`: the branch node whose branch 2 holds
    /// this step. `None` if the id is shorter than `depth`.
    #[must_use]
    pub fn node_at(&self, depth: usize) -> Option<Self> {
        if depth == 0 || depth > self.0.len() {
            return None;
        }
        let mut segments = self.0[..depth].to_vec();
        if let Some(last) = segments.last_mut() {
            last.branch = None;
        }
        Some(Self(segments))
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
        for part in s.split(',') {
            let (rest, branch) = match part.split_once('-') {
                Some((r, b)) => (r, Some(b)),
                None => (part, None),
            };
            let (number, pass) = match rest.split_once('#') {
                Some((n, p)) => (n, Some(p)),
                None => (rest, None),
            };
            let number = parse_number(number, s, Part::Number)?;
            let pass = pass.map(|p| parse_number(p, s, Part::Pass)).transpose()?;
            let branch = branch
                .map(|b| parse_number(b, s, Part::Branch))
                .transpose()?;
            segments.push(Segment {
                number,
                pass,
                branch,
            });
        }
        Ok(Self(segments))
    }
}

impl fmt::Display for StepId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, s) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            write!(f, "{}", s.number)?;
            if let Some(p) = s.pass {
                write!(f, "#{p}")?;
            }
            if let Some(b) = s.branch {
                write!(f, "-{b}")?;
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
            "description": "Positional outline id, levels separated by commas: 3, 3,2,1, 3#2,1 (first child of the second pass of block 3) or 4-2,1 (first child of the second branch of node 4)."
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

#[doc = include_str!("../docs/plan/step_spec.md")]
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
    // Per-step delays are commented out: the plan's `pre_delay_ms` and `post_delay_ms` (and the
    // settings) are enough. To bring them back, uncomment these and the two `.or(spec....)` lines in
    // `Driver::do_run_step`.
    // /// Wait before the step is released, in milliseconds. The plan's `pre_delay_ms` when missing.
    // #[serde(default, skip_serializing_if = "Option::is_none")]
    // pub pre_delay_ms: Option<u64>,
    // /// Wait after the step's result came, in milliseconds. The plan's `post_delay_ms` when missing.
    // #[serde(default, skip_serializing_if = "Option::is_none")]
    // pub post_delay_ms: Option<u64>,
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

/// The `then` nodes (branch 1) go if the condition holds, otherwise the `else` nodes (branch 2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BranchDef {
    /// A short human label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// What the block is for.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descr: String,
    /// CEL: a bool, or a number that picks the branch. `true` is branch 1 (`then`) and `false`
    /// is branch 2 (`else`), as if written `cond ? 1 : 2`. A number is the branch itself, from 1
    /// (0 is reserved); one with no such branch skips the node.
    pub cond: Expr,
    /// Branch 1: the nodes when the condition holds.
    #[serde(default)]
    pub then: Vec<Node>,
    /// Branch 2: the nodes when it does not.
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
        self.groups().into_iter().flat_map(|(_, g)| g).collect()
    }

    /// The children in groups: a branch gives its branches, numbered from 1; any other node
    /// gives one group with no branch.
    #[must_use]
    pub fn groups(&self) -> Vec<(Option<u32>, Vec<&Node>)> {
        match self {
            Node::Step(_) => Vec::new(),
            Node::Sequence(s) => vec![(None, s.steps.iter().collect())],
            Node::Loop(l) => vec![(None, l.body.iter().collect())],
            Node::Branch(b) => vec![
                (Some(1), b.then.iter().collect()),
                (Some(2), b.else_.iter().collect()),
            ],
        }
    }
}

/// Gives every node of the tree its positional id, in document order (a block before its
/// children). Top-level nodes are `1`, `2`, ..; children of `2` are `2,1`, `2,2`, ..; the
/// children of branch `k` of node `4` are `4-k.1`, `4-k.2`, ..: the branch is where the child
/// stands in the tree, so it is in the id. Pass suffixes are never assigned: a pass exists only
/// while the plan runs.
#[must_use]
pub fn assign_ids(steps: &[Node]) -> Vec<(StepId, &Node)> {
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
            for (branch, group) in node.groups() {
                let under = match branch {
                    Some(b) => id.with_branch(b),
                    None => Ok(id.clone()),
                };
                if let Ok(under) = under {
                    walk(&group, Some(&under), out);
                }
            }
        }
    }
    let mut out = Vec::new();
    let top: Vec<&Node> = steps.iter().collect();
    walk(&top, None, &mut out);
    out
}

#[cfg(test)]
#[path = "plan_tree_tests.rs"]
mod tests;
