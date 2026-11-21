//! The typed filter. A selector string compiles to a [`Selector`]; both give the same results.

use std::borrow::Cow;
use std::collections::BTreeMap;

/// How a step relates to the previous step of the chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combinator {
    Descendant,
    Child,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Prefix,
    Suffix,
    Contains,
}

/// `attr` is an xa11y attribute name (`[a-z0-9_]+`); see [`MatchNode::attr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttrTest {
    pub attr: String,
    pub op: Op,
    pub value: String,
}

/// One node test: optional role and attribute tests (states are attributes too).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Compound {
    pub role: Option<String>,
    pub attrs: Vec<AttrTest>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// Relation to the previous step; ignored on the first step.
    pub combinator: Combinator,
    pub compound: Compound,
}

/// Steps joined by combinators; the last step names the nodes selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    pub steps: Vec<Step>,
    /// 1-based: keep only the n-th match of this chain.
    pub nth: Option<usize>,
}

/// A union of chains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    pub alternatives: Vec<Chain>,
}

/// The facts about one node a selector can test.
#[derive(Debug, Clone, Copy)]
pub struct MatchNode<'a> {
    pub role: &'a str,
    pub name: &'a str,
    pub value: Option<&'a str>,
    pub text: Option<&'a str>,
    /// Names of the states that are on (`focused`, `enabled`, ...).
    pub states: &'a [String],
    /// Other attributes the backend reports (`checked`, `row`, `url`, ...).
    pub extra: &'a BTreeMap<String, String>,
    pub password: bool,
}

/// No extra attributes; for nodes that report none.
pub static NO_ATTRS: BTreeMap<String, String> = BTreeMap::new();

/// Boolean attributes every node has: `"true"` when the state is on, else `"false"`.
const ALWAYS_BOOL: &[&str] = &[
    "enabled",
    "visible",
    "focused",
    "active",
    "focusable",
    "selected",
    "editable",
    "modal",
    "required",
    "busy",
];

impl<'a> MatchNode<'a> {
    /// The value of attribute `name` as a string, or `None` when the node has no such
    /// attribute (which matches nothing, as in xa11y). `role`, `name`, `value` and `text`
    /// are fields; the always-present booleans come from `states`; `password` from the
    /// flag; everything else (checked, numeric, url, web_role, ...) from `extra`.
    pub fn attr(&self, name: &str) -> Option<Cow<'a, str>> {
        match name {
            "role" => Some(Cow::Borrowed(self.role)),
            "name" if !self.name.is_empty() => Some(Cow::Borrowed(self.name)),
            "name" => None,
            "value" => self.value.map(Cow::Borrowed),
            "text" => self.text.map(Cow::Borrowed),
            "password" => Some(Cow::Borrowed(bool_str(self.password))),
            n if ALWAYS_BOOL.contains(&n) => {
                Some(Cow::Borrowed(bool_str(self.states.iter().any(|s| s == n))))
            }
            n => self.extra.get(n).map(|v| Cow::Borrowed(v.as_str())),
        }
    }
}

fn bool_str(b: bool) -> &'static str {
    if b {
        "true"
    } else {
        "false"
    }
}

impl Compound {
    pub fn matches(&self, n: &MatchNode<'_>) -> bool {
        if let Some(r) = &self.role {
            if r != n.role {
                return false;
            }
        }
        self.attrs.iter().all(|a| {
            let Some(v) = n.attr(&a.attr) else {
                return false;
            };
            // `=` is exact; the substring operators ignore case (xa11y: lowercase both sides).
            match a.op {
                Op::Eq => v == a.value,
                Op::Prefix => v.to_lowercase().starts_with(&a.value.to_lowercase()),
                Op::Suffix => v.to_lowercase().ends_with(&a.value.to_lowercase()),
                Op::Contains => v.to_lowercase().contains(&a.value.to_lowercase()),
            }
        })
    }
}

impl Chain {
    /// `path` is the ancestors root-first, with the candidate node last. Linear in
    /// `steps * path` (no backtracking).
    pub fn matches(&self, path: &[MatchNode<'_>]) -> bool {
        let n = self.steps.len();
        let len = path.len();
        if n == 0 || len == 0 {
            return false;
        }
        // prev[j]: steps[..i] can end exactly at path[j].
        let mut prev = vec![false; len];
        for (i, step) in self.steps.iter().enumerate() {
            let mut cur = vec![false; len];
            let mut seen_before = false; // any prev[k] true for k < j
            for j in 0..len {
                let anchor = if i == 0 {
                    true
                } else {
                    match step.combinator {
                        Combinator::Child => j > 0 && prev[j - 1],
                        Combinator::Descendant => seen_before,
                    }
                };
                cur[j] = anchor && step.compound.matches(&path[j]);
                if prev[j] {
                    seen_before = true;
                }
            }
            prev = cur;
        }
        prev[len - 1]
    }
}

/// Stateful matcher: applies `:nth` per chain while nodes are visited in document order.
#[derive(Debug)]
pub struct Matcher<'a> {
    selector: &'a Selector,
    counts: Vec<usize>,
}

impl<'a> Matcher<'a> {
    pub fn new(selector: &'a Selector) -> Self {
        Self {
            selector,
            counts: vec![0; selector.alternatives.len()],
        }
    }

    /// True when the last node of `path` is selected. Call once per node in document order.
    pub fn accept(&mut self, path: &[MatchNode<'_>]) -> bool {
        let mut hit = false;
        for (i, chain) in self.selector.alternatives.iter().enumerate() {
            if chain.matches(path) {
                self.counts[i] += 1;
                if chain.nth.is_none_or(|n| n == self.counts[i]) {
                    hit = true;
                }
            }
        }
        hit
    }
}

impl Selector {
    pub fn matcher(&self) -> Matcher<'_> {
        Matcher::new(self)
    }

    /// `button`
    pub fn role(role: &str) -> Self {
        Selector {
            alternatives: vec![Chain {
                steps: vec![Step {
                    combinator: Combinator::Descendant,
                    compound: Compound {
                        role: Some(role.to_string()),
                        ..Compound::default()
                    },
                }],
                nth: None,
            }],
        }
    }

    /// Add `[name='v']` to the last step of the first chain.
    pub fn name_eq(mut self, v: &str) -> Self {
        if let Some(step) = self
            .alternatives
            .first_mut()
            .and_then(|c| c.steps.last_mut())
        {
            step.compound.attrs.push(AttrTest {
                attr: "name".to_string(),
                op: Op::Eq,
                value: v.to_string(),
            });
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n<'a>(role: &'a str, name: &'a str, states: &'a [String]) -> MatchNode<'a> {
        MatchNode {
            role,
            name,
            value: None,
            text: None,
            states,
            extra: &NO_ATTRS,
            password: false,
        }
    }

    fn step(c: Combinator, role: &str) -> Step {
        Step {
            combinator: c,
            compound: Compound {
                role: Some(role.into()),
                ..Compound::default()
            },
        }
    }

    #[test]
    fn role_and_name() {
        let none: Vec<String> = vec![];
        let sel = Selector::role("button").name_eq("OK");
        let c = &sel.alternatives[0];
        assert!(c.matches(&[n("button", "OK", &none)]));
        assert!(!c.matches(&[n("button", "No", &none)]));
        assert!(!c.matches(&[n("link", "OK", &none)]));
    }

    #[test]
    fn child_and_descendant() {
        let none: Vec<String> = vec![];
        let child = Chain {
            steps: vec![
                step(Combinator::Descendant, "group"),
                step(Combinator::Child, "button"),
            ],
            nth: None,
        };
        let desc = Chain {
            steps: vec![
                step(Combinator::Descendant, "window"),
                step(Combinator::Descendant, "button"),
            ],
            nth: None,
        };
        let direct = [
            n("window", "", &none),
            n("group", "", &none),
            n("button", "", &none),
        ];
        assert!(child.matches(&direct));
        assert!(desc.matches(&direct));
        let deeper = [
            n("group", "", &none),
            n("panel", "", &none),
            n("button", "", &none),
        ];
        assert!(!child.matches(&deeper));
    }

    #[test]
    fn states_required() {
        let focused = vec!["focused".to_string()];
        let none: Vec<String> = vec![];
        let test = |v: &str| Compound {
            attrs: vec![AttrTest {
                attr: "focused".into(),
                op: Op::Eq,
                value: v.into(),
            }],
            ..Compound::default()
        };
        assert!(test("true").matches(&n("button", "", &focused)));
        assert!(!test("true").matches(&n("button", "", &none)));
        // Always-present booleans are "false" when the state is off.
        assert!(test("false").matches(&n("button", "", &none)));
    }

    #[test]
    fn attribute_classes_resolve() {
        let none: Vec<String> = vec![];
        let mut extra = BTreeMap::new();
        extra.insert("checked".to_string(), "on".to_string());
        extra.insert("row".to_string(), "2".to_string());
        extra.insert("url".to_string(), "https://x.test/a".to_string());
        let node = MatchNode {
            extra: &extra,
            password: true,
            ..n("link", "Home Page", &none)
        };
        assert_eq!(node.attr("checked").as_deref(), Some("on"));
        assert_eq!(node.attr("row").as_deref(), Some("2"));
        assert_eq!(node.attr("url").as_deref(), Some("https://x.test/a"));
        assert_eq!(node.attr("password").as_deref(), Some("true"));
        assert_eq!(node.attr("web_role"), None);
        assert_eq!(node.attr("enabled").as_deref(), Some("false"));
        // Substring operators ignore case; `=` does not.
        let t = |op, v: &str| Compound {
            attrs: vec![AttrTest {
                attr: "name".into(),
                op,
                value: v.into(),
            }],
            ..Compound::default()
        };
        assert!(t(Op::Contains, "page").matches(&node));
        assert!(t(Op::Prefix, "HOME").matches(&node));
        assert!(t(Op::Suffix, "PAGE").matches(&node));
        assert!(!t(Op::Eq, "home page").matches(&node));
    }

    #[test]
    fn nth_counts_per_chain() {
        let none: Vec<String> = vec![];
        let mut sel = Selector::role("button");
        sel.alternatives[0].nth = Some(2);
        let mut m = sel.matcher();
        let p = [n("button", "", &none)];
        assert!(!m.accept(&p));
        assert!(m.accept(&p));
        assert!(!m.accept(&p));
    }
}
