//! What a step acts on: an xa11y selector.

use std::borrow::Cow;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use hf_driver::StepError;
use schemars::{json_schema, JsonSchema, Schema, SchemaGenerator};
use serde::Deserialize;
use xa11y::{Element, Locator, Provider};

/// An xa11y selector, for example a stable id selector: `[stable_id="btn-back"]`. It must match
/// exactly one element; the step passes it to xa11y.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Target(String);

impl Target {
    /// The one element the selector matches, searched from xa11y's system root (every
    /// application), which is the only root a selector alone can mean. xa11y narrows the search
    /// by the selector's first role, name or id, so no wider walk is made than the selector asks.
    ///
    /// # Errors
    /// `BadTarget` when the selector is malformed, matches nothing, or matches several: an act
    /// is never aimed at the first of many.
    pub fn resolve(&self, provider: &Arc<dyn Provider>) -> Result<Element, StepError> {
        let (mut found, skipped) = find_all(provider, &self.0)?;
        match found.len() {
            0 => Err(StepError::BadTarget(format!(
                "selector {:?} matches nothing{}{}",
                self.0,
                skipped_note(&skipped),
                unknown_roles_hint(&self.0).map_or_else(String::new, |h| format!(" ({h})"))
            ))),
            1 => Ok(found.remove(0)),
            n => Err(StepError::BadTarget(format!(
                "selector {:?} matches {n} elements; make it match one (a stable id does)",
                self.0
            ))),
        }
    }
}

/// The role names a selector uses that are not roles: lowercase names (`text_box`) that xa11y
/// treats as a platform role and so matches nothing, with no error. Roles are the snake_case names of
/// `xa11y::Role` (`text_field`, `check_box`, ...); platform names have capitals (`AXButton`).
pub(crate) fn unknown_roles(selector: &str) -> Vec<String> {
    let mut found = Vec::new();
    let (mut depth, mut quote) = (0_usize, None::<char>);
    let mut at_start = true;
    let mut chars = selector.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '[' | '(' => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            c if depth == 0 && (c.is_whitespace() || matches!(c, '>' | ',' | '+' | '~')) => {
                at_start = true;
            }
            c if depth == 0 && at_start && (c.is_ascii_alphabetic() || c == '_') => {
                let mut name = String::from(c);
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_alphanumeric() || n == '_' {
                        name.push(n);
                        chars.next();
                    } else {
                        break;
                    }
                }
                at_start = false;
                let lower = name
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_');
                if lower && xa11y::Role::from_snake_case(&name).is_none() && !found.contains(&name)
                {
                    found.push(name);
                }
            }
            _ => at_start = false,
        }
    }
    found
}

/// What to tell the caller when a selector matched nothing and names a role that does not exist.
pub(crate) fn unknown_roles_hint(selector: &str) -> Option<String> {
    let names = unknown_roles(selector);
    if names.is_empty() {
        return None;
    }
    Some(format!(
        "{} {} not a role, so nothing can match; roles are snake_case names such as window, toolbar, \
         button, link, heading, text_field (an edit box), check_box, combo_box, web_area, group",
        names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", "),
        if names.len() == 1 { "is" } else { "are" }
    ))
}

/// An application that could not be searched, and why.
pub(crate) type Skipped = (String, String);

/// What a note on skipped applications says, for an error message; empty if none.
fn skipped_note(skipped: &[Skipped]) -> String {
    if skipped.is_empty() {
        return String::new();
    }
    let list: Vec<String> = skipped
        .iter()
        .map(|(app, why)| format!("{app}: {why}"))
        .collect();
    format!(" (not searched: {})", list.join("; "))
}

/// The elements `selector` matches in every application. If the search over the whole desktop
/// fails because one application exposes no accessibility tree (a Chromium browser started without
/// the flags), each application is searched on its own, and the one that cannot be read is left
/// out and named in the second value, instead of hiding every other application.
///
/// # Errors
/// `BadTarget` when the selector is malformed or the search fails for another reason.
pub(crate) fn find_all(
    provider: &Arc<dyn Provider>,
    selector: &str,
) -> Result<(Vec<Element>, Vec<Skipped>), StepError> {
    let bad = |e: xa11y::Error| StepError::BadTarget(format!("selector {selector:?}: {e}"));
    match Locator::new(Arc::clone(provider), None, selector).elements() {
        Ok(found) => Ok((found, Vec::new())),
        Err(xa11y::Error::AccessibilityNotEnabled { .. }) => {
            let apps = provider.get_children(None).map_err(bad)?;
            let (mut found, mut skipped) = (Vec::new(), Vec::new());
            for app in apps {
                let name = app.name.clone().unwrap_or_default();
                match Locator::new_for_app(Arc::clone(provider), app, selector).elements() {
                    Ok(mut f) => found.append(&mut f),
                    Err(e) => skipped.push((name, e.to_string())),
                }
            }
            Ok((found, skipped))
        }
        Err(e) => Err(bad(e)),
    }
}

impl FromStr for Target {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Target(text.to_owned()))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl JsonSchema for Target {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Target")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "xa11y selector, for example a stable id selector: [stable_id=\"btn-back\"]"
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_not_a_role_is_found_whatever_the_rest_of_the_selector_is() {
        assert_eq!(unknown_roles("text_box"), ["text_box"]);
        assert_eq!(
            unknown_roles(r#"window[name*="Chrome"] text_box[name="Address"], combobox"#),
            ["text_box", "combobox"]
        );
        assert_eq!(unknown_roles("window > text_box:nth(2)"), ["text_box"]);
    }

    #[test]
    fn real_roles_platform_names_attributes_and_quoted_text_are_not_flagged() {
        for ok in [
            "window",
            "text_field",
            r#"window[name*="text_box"] link"#,
            "[stable_id=\"x\"]",
            "AXButton",
            "PUSH_BUTTON",
            "button, check_box",
            "*",
            "",
        ] {
            assert!(
                unknown_roles(ok).is_empty(),
                "{ok}: {:?}",
                unknown_roles(ok)
            );
        }
    }

    #[test]
    fn the_hint_names_the_roles_to_use() {
        let hint = unknown_roles_hint("text_box").unwrap();
        assert!(
            hint.contains("`text_box` is not a role") && hint.contains("text_field"),
            "{hint}"
        );
        assert!(unknown_roles_hint("link").is_none());
    }
}
