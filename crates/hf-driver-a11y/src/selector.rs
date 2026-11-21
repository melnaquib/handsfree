//! Selector parser: the grammar of xa11y 0.16.1 (`xa11y-core` `selector.rs`), compiled to a
//! [`Selector`].
//!
//! ```text
//! selector := chain (',' chain)*
//! chain    := compound ((ws* '>' ws* | ws+) compound)*
//! compound := (role | '*')? ("[" attr op quoted "]")* nth?
//! role     := [A-Za-z0-9_]+            (snake_case role or a platform role name)
//! attr     := [a-z0-9_]+               (states are attributes: [focused="true"])
//! op       := "=" | "^=" | "$=" | "*="  (the last three ignore case; no regex)
//! quoted   := '...' | "..."             (no escapes; use the other quote for a quote)
//! nth      := ":nth(" [1-9][0-9]* ")"   (1-based; ours: last in the chain only)
//! ```
//! Typed attributes are checked when parsed, as xa11y does: the numeric ones (`row`, `column`,
//! `row_span`, `column_span`, `index`, `size`, `depth`, `row_count`, `column_count`,
//! `heading_level`) take a non-negative integer and only `=` (counts also `"unknown"`);
//! `header` takes `"column"` or `"row"`; booleans take `"true"`/`"false"`; `checked` takes
//! `"on"`, `"off"` or `"mixed"`; `hidden_reason`, `landmark_type` and `live` take their set
//! of names with `=`. `:state(x)` does not exist: write `[x="true"]`.
//! Hand written, single pass, no regex.

use crate::error::SelectorError;
use crate::filter::{AttrTest, Chain, Combinator, Compound, Op, Selector, Step};

/// Longest selector string accepted, in bytes (the string comes from a model).
pub const MAX_SELECTOR_LEN: usize = 65_536;

pub fn parse(input: &str) -> Result<Selector, SelectorError> {
    let mut p = Parser {
        s: input.as_bytes(),
        text: input,
        i: 0,
    };
    if input.len() > MAX_SELECTOR_LEN {
        p.i = MAX_SELECTOR_LEN;
        return Err(p.err("selector too long"));
    }
    p.skip_ws();
    if p.at_end() {
        return Err(p.err("empty selector"));
    }
    let mut alternatives = vec![p.chain()?];
    loop {
        p.skip_ws();
        if p.at_end() {
            break;
        }
        if p.peek() == Some(b',') {
            p.i += 1;
            p.skip_ws();
            if p.at_end() {
                return Err(p.err("empty selector after ','"));
            }
            alternatives.push(p.chain()?);
        } else {
            return Err(p.err("unexpected character"));
        }
    }
    Ok(Selector { alternatives })
}

struct Parser<'a> {
    s: &'a [u8],
    text: &'a str,
    i: usize,
}

impl Parser<'_> {
    fn err(&self, message: &str) -> SelectorError {
        SelectorError {
            pos: self.i,
            message: message.to_string(),
        }
    }

    fn at_end(&self) -> bool {
        self.i >= self.s.len()
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n')) {
            self.i += 1;
        }
    }

    fn ident(&mut self) -> &str {
        let start = self.i;
        while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == b'_') {
            self.i += 1;
        }
        &self.text[start..self.i]
    }

    fn chain(&mut self) -> Result<Chain, SelectorError> {
        let (first, mut nth) = self.compound()?;
        let mut steps = vec![Step {
            combinator: Combinator::Descendant,
            compound: first,
        }];
        if nth.is_some() {
            self.skip_ws();
            if !(self.at_end() || self.peek() == Some(b',')) {
                return Err(self.err(":nth must be last in the chain"));
            }
        }
        loop {
            let before = self.i;
            self.skip_ws();
            let had_ws = self.i > before;
            if self.at_end() || self.peek() == Some(b',') {
                break;
            }
            let combinator = if self.peek() == Some(b'>') {
                self.i += 1;
                self.skip_ws();
                Combinator::Child
            } else if had_ws {
                Combinator::Descendant
            } else {
                return Err(self.err("unexpected character"));
            };
            let (compound, n) = self.compound()?;
            steps.push(Step {
                combinator,
                compound,
            });
            if n.is_some() {
                nth = n;
                self.skip_ws();
                if !(self.at_end() || self.peek() == Some(b',')) {
                    return Err(self.err(":nth must be last in the chain"));
                }
            }
        }
        Ok(Chain { steps, nth })
    }

    /// Returns the compound and a trailing `:nth(n)` if present.
    fn compound(&mut self) -> Result<(Compound, Option<usize>), SelectorError> {
        let mut c = Compound::default();
        let mut nth = None;
        let mut any = false;
        if self.peek() == Some(b'*') {
            self.i += 1;
            any = true;
        } else {
            let role = self.ident().to_string();
            if role == "navigation" {
                self.i -= role.len();
                return Err(self.err(
                    "`navigation` is not a role: write landmark[landmark_type=\"navigation\"]",
                ));
            }
            if !role.is_empty() {
                c.role = Some(role);
                any = true;
            }
        }
        while self.peek() == Some(b'[') {
            self.i += 1;
            c.attrs.push(self.attr_test()?);
            any = true;
        }
        if self.peek() == Some(b':') {
            let at = self.i;
            self.i += 1;
            let name = self.ident().to_string();
            if name != "nth" || self.peek() != Some(b'(') {
                self.i = at;
                return Err(self.err(if name == "state" {
                    "unknown pseudo-class ':state'; states are attributes: write [focused=\"true\"]"
                } else {
                    "unknown pseudo-class (only :nth(n) exists)"
                }));
            }
            self.i += 1;
            let start = self.i;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.i += 1;
            }
            let n: usize = self.text[start..self.i]
                .parse()
                .map_err(|_| self.err("expected a number"))?;
            if n == 0 {
                return Err(self.err(":nth is 1-based"));
            }
            self.expect(b')')?;
            nth = Some(n);
            any = true;
        }
        if !any {
            return Err(self.err("expected a role, '*', '[' or ':'"));
        }
        Ok((c, nth))
    }

    fn expect(&mut self, ch: u8) -> Result<(), SelectorError> {
        if self.peek() == Some(ch) {
            self.i += 1;
            Ok(())
        } else {
            Err(self.err(&format!("expected '{}'", ch as char)))
        }
    }

    fn attr_test(&mut self) -> Result<AttrTest, SelectorError> {
        let attr = self.ident().to_string();
        if attr.is_empty() {
            return Err(self.err("expected an attribute name"));
        }
        let op = match (self.peek(), self.s.get(self.i + 1).copied()) {
            (Some(b'='), _) => {
                self.i += 1;
                Op::Eq
            }
            (Some(b'^'), Some(b'=')) => {
                self.i += 2;
                Op::Prefix
            }
            (Some(b'$'), Some(b'=')) => {
                self.i += 2;
                Op::Suffix
            }
            (Some(b'*'), Some(b'=')) => {
                self.i += 2;
                Op::Contains
            }
            _ => return Err(self.err("unknown operator (use =, ^=, $=, *=; ~= is not supported)")),
        };
        let at = self.i;
        let value = self.string()?;
        let value =
            typed_value(&attr, op, &value).map_err(|message| SelectorError { pos: at, message })?;
        self.expect(b']')?;
        Ok(AttrTest { attr, op, value })
    }

    /// A quoted string without escapes, like xa11y: it runs to the next matching quote.
    fn string(&mut self) -> Result<String, SelectorError> {
        let quote = match self.peek() {
            Some(q @ (b'\'' | b'"')) => q,
            _ => return Err(self.err("expected a quoted string")),
        };
        let open = self.i;
        let body = self.i + 1;
        match self.s[body..].iter().position(|&b| b == quote) {
            Some(len) => {
                self.i = body + len + 1;
                Ok(self.text[body..body + len].to_string())
            }
            None => {
                self.i = open;
                Err(self.err("unterminated string"))
            }
        }
    }
}

const NUMERIC: &[&str] = &[
    "row",
    "column",
    "row_span",
    "column_span",
    "index",
    "size",
    "depth",
    "row_count",
    "column_count",
    "heading_level",
];
const COUNTS: &[&str] = &["size", "row_count", "column_count"];
const BOOLS: &[&str] = &[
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
    "password",
    "expanded",
    "minimized",
    "maximized",
    "fullscreen",
];

/// Closed value sets, as in xa11y 0.16.1 (`element.rs`, `semantics.rs`).
fn enum_values(attr: &str) -> Option<&'static [&'static str]> {
    Some(match attr {
        "checked" => &["on", "off", "mixed"],
        "hidden_reason" => &["window_minimized", "scrolled_out", "not_showing", "unknown"],
        "landmark_type" => &[
            "banner",
            "complementary",
            "contentinfo",
            "form",
            "main",
            "navigation",
            "region",
            "search",
            "unknown",
        ],
        "live" => &["off", "polite", "assertive"],
        a if BOOLS.contains(&a) => &["true", "false"],
        _ => return None,
    })
}

/// Validate (and canonicalise) the value of a typed attribute at parse time.
fn typed_value(attr: &str, op: Op, value: &str) -> Result<String, String> {
    if let Some(set) = enum_values(attr) {
        if op == Op::Eq && !set.contains(&value) {
            return Err(format!(
                "attribute {attr:?} cannot equal {value:?}: expected one of {}",
                set.join(", ")
            ));
        }
        return Ok(value.to_string());
    }
    if attr == "header" {
        if op != Op::Eq {
            return Err("attribute \"header\" only supports '='".into());
        }
        return match value {
            "column" | "row" => Ok(value.to_string()),
            _ => Err(format!(
                "attribute \"header\" takes \"column\" or \"row\", got {value:?}"
            )),
        };
    }
    if NUMERIC.contains(&attr) {
        if op != Op::Eq {
            return Err(format!(
                "attribute {attr:?} is numeric and only supports '='"
            ));
        }
        if COUNTS.contains(&attr) && value == "unknown" {
            return Ok(value.to_string());
        }
        let n: u32 = value.parse().map_err(|_| {
            let also = if COUNTS.contains(&attr) {
                " or \"unknown\""
            } else {
                ""
            };
            format!("attribute {attr:?} takes a non-negative integer{also}, got {value:?}")
        })?;
        return Ok(n.to_string());
    }
    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Selector {
        parse(s).unwrap()
    }

    fn err(s: &str) -> SelectorError {
        parse(s).unwrap_err()
    }

    #[test]
    fn simple_forms() {
        assert_eq!(
            p("button[name='OK']"),
            Selector::role("button").name_eq("OK")
        );
        assert_eq!(
            p("button[name=\"OK\"]"),
            Selector::role("button").name_eq("OK")
        );
        let c = &p("text_field[name^='Search']").alternatives[0].steps[0].compound;
        assert_eq!(c.attrs[0].op, Op::Prefix);
        assert_eq!(
            p("*").alternatives[0].steps[0].compound,
            Compound::default()
        );
        // Platform role names keep their case.
        assert_eq!(
            p("AXButton").alternatives[0].steps[0]
                .compound
                .role
                .as_deref(),
            Some("AXButton")
        );
    }

    #[test]
    fn combinators_union_nth() {
        let s = p("group > button, window  link:nth(2)");
        assert_eq!(s.alternatives.len(), 2);
        assert_eq!(s.alternatives[0].steps[1].combinator, Combinator::Child);
        assert_eq!(
            s.alternatives[1].steps[1].combinator,
            Combinator::Descendant
        );
        assert_eq!(s.alternatives[1].nth, Some(2));
        assert_eq!(p("button:nth(1)").alternatives[0].nth, Some(1));
        assert_eq!(p(":nth(3)").alternatives[0].nth, Some(3));
        assert_eq!(
            p("button[enabled=\"true\"]:nth(2)").alternatives[0].nth,
            Some(2)
        );
    }

    #[test]
    fn strings_have_no_escapes() {
        // A backslash is literal; the other quote carries a quote.
        let s = p(r"button[name='a\b']");
        assert_eq!(s.alternatives[0].steps[0].compound.attrs[0].value, r"a\b");
        let s = p(r#"button[name="it's"]"#);
        assert_eq!(s.alternatives[0].steps[0].compound.attrs[0].value, "it's");
        assert!(parse(r"button[name='it\'s']").is_err());
    }

    #[test]
    fn state_attributes_replace_the_state_pseudo() {
        let c = &p("button[focused=\"true\"]").alternatives[0].steps[0].compound;
        assert_eq!(
            (c.attrs[0].attr.as_str(), c.attrs[0].value.as_str()),
            ("focused", "true")
        );
        let e = err("button:state(focused)");
        assert_eq!(e.pos, 6);
        assert!(e.message.contains("[focused=\"true\"]"), "{e}");
    }

    #[test]
    fn boolean_and_enum_attributes() {
        for ok in [
            "[enabled=\"false\"]",
            "[checked=\"mixed\"]",
            "[hidden_reason=\"scrolled_out\"]",
            "[landmark_type=\"contentinfo\"]",
            "[live=\"polite\"]",
            "[expanded=\"true\"]",
            "[name*=\"x\"]",
            "[unknown_attr=\"anything\"]",
        ] {
            assert!(parse(ok).is_ok(), "{ok}");
        }
        for bad in [
            "[enabled=\"yes\"]",
            "[checked=\"true\"]",
            "[hidden_reason=\"gone\"]",
            "[live=\"loud\"]",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        // Substring operators are not checked on closed sets, as in xa11y.
        assert!(parse("[checked*=\"o\"]").is_ok());
    }

    #[test]
    fn numeric_attributes_are_canonical() {
        let c = &p("table_cell[row=\"007\"][column=\"0\"]").alternatives[0].steps[0].compound;
        assert_eq!(c.attrs[0].value, "7");
        assert_eq!(c.attrs[1].value, "0");
        assert!(parse("table[row_count=\"unknown\"]").is_ok());
        assert!(parse("heading[heading_level=\"2\"]").is_ok());
        for bad in [
            "cell[row=\"-1\"]",
            "cell[row=\"x\"]",
            "cell[row^=\"1\"]",
            "cell[index=\"unknown\"]",
            "cell[heading_level*=\"1\"]",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        let e = err("cell[row=\"x\"]");
        assert_eq!(e.pos, 9);
    }

    #[test]
    fn header_url_and_web_role() {
        assert!(parse("table_cell[header=\"column\"]").is_ok());
        assert!(parse("table_cell[header=\"both\"]").is_err());
        assert!(parse("table_cell[header^=\"c\"]").is_err());
        assert!(parse("link[url^=\"https://\"]").is_ok());
        assert!(parse("[web_role=\"tab\"]").is_ok());
    }

    #[test]
    fn errors_name_the_position() {
        let cases = [
            ("", 0),
            ("button[name='x", 12),
            ("button[name~='x']", 11),
            ("a,", 2),
            ("button:nth(0)", 12),
            ("a:nth(1) b", 9),
            ("a:foo(1)", 1),
            ("a $", 2),
            ("button[name='x'", 15),
            ("navigation", 0),
            ("*button", 1),
        ];
        for (input, pos) in cases {
            let e = parse(input).unwrap_err();
            assert_eq!(e.pos, pos, "{input}: {e}");
        }
    }

    #[test]
    fn rejects_overlong_selector() {
        let long = "a".repeat(MAX_SELECTOR_LEN + 1);
        let e = parse(&long).unwrap_err();
        assert!(e.to_string().contains("too long"));
        assert!(parse(&"a".repeat(MAX_SELECTOR_LEN)).is_ok());
    }
}
