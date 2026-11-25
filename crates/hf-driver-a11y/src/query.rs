//! A typed way to compose a selector. It only builds the selector string; xa11y does the rest.
//! The grammar has no escapes, so a value that holds both quote kinds cannot be written.

use std::fmt;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QueryError {
    #[error("value holds both quote kinds and xa11y selectors have no escapes: {0}")]
    BothQuotes(String),
    #[error("not a role or attribute name (use a-z, 0-9, _): {0}")]
    BadName(String),
}

/// A selector under construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    text: String,
    error: Option<QueryError>,
}

fn name_ok(n: &str) -> bool {
    !n.is_empty()
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Query {
    /// A role such as `button` (snake_case).
    pub fn role(role: &str) -> Self {
        let error = (!name_ok(role)).then(|| QueryError::BadName(role.to_string()));
        Query {
            text: role.to_string(),
            error,
        }
    }

    /// Any role (`*`).
    pub fn any() -> Self {
        Query {
            text: "*".into(),
            error: None,
        }
    }

    fn attr(mut self, name: &str, op: &str, value: &str) -> Self {
        if self.error.is_some() {
            return self;
        }
        if !name_ok(name) {
            self.error = Some(QueryError::BadName(name.to_string()));
            return self;
        }
        let quote = match (value.contains('"'), value.contains('\'')) {
            (false, _) => '"',
            (true, false) => '\'',
            (true, true) => {
                self.error = Some(QueryError::BothQuotes(value.to_string()));
                return self;
            }
        };
        self.text
            .push_str(&format!("[{name}{op}{quote}{value}{quote}]"));
        self
    }

    pub fn attr_eq(self, name: &str, value: &str) -> Self {
        self.attr(name, "=", value)
    }

    pub fn attr_prefix(self, name: &str, value: &str) -> Self {
        self.attr(name, "^=", value)
    }

    pub fn attr_suffix(self, name: &str, value: &str) -> Self {
        self.attr(name, "$=", value)
    }

    pub fn attr_contains(self, name: &str, value: &str) -> Self {
        self.attr(name, "*=", value)
    }

    /// `[name="value"]`, the most common filter.
    pub fn name_eq(self, value: &str) -> Self {
        self.attr_eq("name", value)
    }

    /// `:nth(n)` (1-based).
    pub fn nth(mut self, n: usize) -> Self {
        self.text.push_str(&format!(":nth({n})"));
        self
    }

    fn join(mut self, sep: &str, other: Query) -> Self {
        if self.error.is_none() {
            self.error = other.error;
        }
        self.text.push_str(sep);
        self.text.push_str(&other.text);
        self
    }

    /// Direct child: `a > b`.
    pub fn child(self, other: Query) -> Self {
        self.join(" > ", other)
    }

    /// Descendant at any depth: `a b`.
    pub fn descendant(self, other: Query) -> Self {
        self.join(" ", other)
    }

    /// Union of two selectors: `a, b`.
    pub fn or(self, other: Query) -> Self {
        self.join(", ", other)
    }

    /// The selector string, or the first problem found while building it.
    pub fn build(&self) -> Result<String, QueryError> {
        match &self.error {
            Some(e) => Err(e.clone()),
            None => Ok(self.text.clone()),
        }
    }
}

impl fmt::Display for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn builds_xa11y_selectors() {
        let q = Query::role("button").name_eq("OK");
        assert_eq!(q.build().unwrap(), r#"button[name="OK"]"#);
        let q = Query::role("toolbar").child(Query::role("button").attr_prefix("name", "Ba"));
        assert_eq!(q.build().unwrap(), r#"toolbar > button[name^="Ba"]"#);
        let q = Query::role("list")
            .descendant(Query::role("list_item").nth(2))
            .or(Query::any().attr_eq("enabled", "false"));
        assert_eq!(
            q.build().unwrap(),
            r#"list list_item:nth(2), *[enabled="false"]"#
        );
    }

    #[test]
    fn single_quotes_when_value_has_double_quotes() {
        let q = Query::role("button").name_eq(r#"say "hi""#);
        assert_eq!(q.build().unwrap(), r#"button[name='say "hi"']"#);
    }

    #[test]
    fn both_quote_kinds_are_refused() {
        let q = Query::role("button").name_eq(r#"it's "x""#);
        assert!(matches!(q.build(), Err(QueryError::BothQuotes(_))));
    }

    #[test]
    fn bad_names_are_refused() {
        assert!(matches!(
            Query::role("Button").build(),
            Err(QueryError::BadName(_))
        ));
        assert!(matches!(
            Query::role("button").attr_eq("na me", "x").build(),
            Err(QueryError::BadName(_))
        ));
    }
}
