//! `step_doc`: Prepends the constant paragraph about expressions to the step's doc comment. Empty for now: the item
//! goes through as it came.

use proc_macro2::TokenStream;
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
All Function arguments are Replaceable with Expr{scheme, kind, body}, and can be set in the plan, or in the step call.
* `RunContext` - Only set when part of plan: {driver_id, plan_id, run_id, step_id},
";

const STEP_DOC: &str = "Can be called directly. Or much more efficiently, as part of multi step plan.
# Arguments
All Function arguments are Replaceable with Expr{scheme, kind, body}, and can be set in the plan, or in the step call.
* `RunContext` - Only set when part of plan: {driver_id, plan_id, run_id, step_id},
";

/// Chained from `step_read` and `step_act` with the parsed arguments and the item: puts the constant
/// paragraph in front of the step's own doc comment.
pub fn step_doc(_args: &StepProcArgs, item: TokenStream) -> TokenStream {
    quote! {
        #[doc = #STEP_DOC]
        #item
    }
}
