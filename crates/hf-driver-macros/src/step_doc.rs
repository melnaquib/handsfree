//! `step_doc`: the constant paragraph before the step's doc comment, and a `# Notes` section after
//! it that lists the `limits`, `security` and `plan` members the author set.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::quote;

use crate::step_args::StepProcArgs;

#[allow(dead_code)]
const STEP_PLAN_DOC: &str = "Desktop Step Tool:tools.
Can be called directly. Or much more efficiently, as part of multi step plan.
By sending a plan first using make_plan_* tools, and then call this tool after.
Plans are more automatic, efficent, fast, interactive, user engaing.
1. call appropriate make_plan_* tool.
2. Then call this tool, and other tools in plan together.

# Arguments
Every argument can be replaced through `run_cxt.args_overrides`: a map of argument name to Expr{scheme, kind, body}.
Overrides are ignored until the middleware that evaluates them exists.
* `scheme` says who reads `body`: `xa11y_stable_id` and `xa11y_selector` look an element up, `cel` computes a value.
* `kind` is a free string saying what comes out: `element`, `window`, `string`, `bool`, `json`.
* `run_cxt` - Only set when part of plan: {driver_id, plan_id, run_id, step_id, args_overrides},
";

const STEP_DOC: &str = "Can be called directly. Or much more efficiently, as part of multi step plan.
# Arguments
Every argument can be replaced through `run_cxt.args_overrides`: a map of argument name to Expr{scheme, kind, body}.
Overrides are ignored until the middleware that evaluates them exists.
* `scheme` says who reads `body`: `xa11y_stable_id` and `xa11y_selector` look an element up, `cel` computes a value.
* `kind` is a free string saying what comes out: `element`, `window`, `string`, `bool`, `json`.
* `run_cxt` - Only set when part of plan: {driver_id, plan_id, run_id, step_id, args_overrides},
";

/// Chained from `step_read` and `step_act` with the parsed arguments and the item. Puts
/// [`STEP_DOC`] in front of the step's own doc comment, and after it a `# Notes` section: always
/// there, then one line for each of `limits`, `security` and `plan` that has a member set.
pub fn step_doc(args: &StepProcArgs, item: TokenStream) -> TokenStream {
    let (attrs, rest) = split_attributes(item);
    let notes = notes(args);
    quote! {
        #[doc = #STEP_DOC]
        #attrs
        #[doc = ""]
        #[doc = "# Notes"]
        #(#[doc = #notes])*
        #rest
    }
}

/// The item's leading outer attributes, and the rest.
fn split_attributes(item: TokenStream) -> (TokenStream, TokenStream) {
    let mut tokens = item.into_iter().peekable();
    let mut attrs = Vec::new();
    while let Some(TokenTree::Punct(p)) = tokens.peek() {
        if p.as_char() != '#' {
            break;
        }
        let hash = tokens.next();
        match tokens.peek() {
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket => {
                attrs.extend(hash);
                attrs.extend(tokens.next());
            }
            _ => {
                // Not an attribute: give the `#` back to the rest.
                let rest = hash.into_iter().chain(tokens).collect();
                return (attrs.into_iter().collect(), rest);
            }
        }
    }
    (attrs.into_iter().collect(), tokens.collect())
}

/// One line for each of `limits`, `security` and `plan` that has a member set, as
/// `group: {member: value, ...}` with only the members that are set.
fn notes(args: &StepProcArgs) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(g) = &args.limits {
        push(
            &mut lines,
            "limits",
            [
                ("timeout_ms", g.timeout_ms.map(|v| v.to_string())),
                ("cancellable", g.cancellable.map(|v| v.to_string())),
                (
                    "max_result_bytes",
                    g.max_result_bytes.map(|v| v.to_string()),
                ),
            ],
        );
    }
    if let Some(g) = &args.security {
        push(
            &mut lines,
            "security",
            [
                (
                    "permission",
                    g.permission.as_ref().map(|v| format!("{v:?}")),
                ),
                (
                    "sensitive_output",
                    g.sensitive_output.map(|v| v.to_string()),
                ),
            ],
        );
    }
    if let Some(g) = &args.plan {
        push(
            &mut lines,
            "plan",
            [
                ("settle_delay_ms", g.settle_delay_ms.map(|v| v.to_string())),
                ("screenshot", g.screenshot.map(|v| v.name().to_string())),
                ("changes_ui", g.changes_ui.map(|v| v.to_string())),
                ("save_point", g.save_point.map(|v| v.name().to_string())),
                ("uses_input", g.uses_input.map(|v| v.to_string())),
                ("needs_focus", g.needs_focus.map(|v| v.to_string())),
                ("human_ix", g.human_ix.map(|v| v.name().to_string())),
            ],
        );
    }
    lines
}

/// Adds `name: {member: value, ...}` when any member is set.
fn push<const N: usize>(lines: &mut Vec<String>, name: &str, members: [(&str, Option<String>); N]) {
    let set: Vec<String> = members
        .into_iter()
        .filter_map(|(m, v)| v.map(|v| format!("{m}: {v}")))
        .collect();
    if !set.is_empty() {
        lines.push(format!("{name}: {{{}}}", set.join(", ")));
    }
}

#[cfg(test)]
#[path = "step_doc_tests.rs"]
mod tests;
