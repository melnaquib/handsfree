//! What an author may write in `#[step_read(...)]` / `#[step_act(...)]`. Every group and every
//! member is optional; `None` takes the default of the step's kind. Nothing reads the members
//! yet: the macros only check them.
#![allow(dead_code)]

use darling::FromMeta;

#[derive(Debug, Default, Clone, PartialEq, FromMeta)]
pub struct StepProcArgs {
    pub safety: Option<StepSafetyArgs>,
    pub limits: Option<StepLimitArgs>,
    pub security: Option<StepSecurityArgs>,
    pub plan: Option<StepPlanArgs>,
    // pub platforms: Option<Vec<StepPlatform>>,
}

/// The MCP annotations.
#[derive(Debug, Default, Clone, PartialEq, FromMeta)]
pub struct StepSafetyArgs {
    /// Set by the tag (`step_read` = true, `step_act` = false); writing it is a compile error.
    pub read_only: Option<bool>,
    pub destructive: Option<bool>,
    pub idempotent: Option<bool>,
    pub open_world: Option<bool>,
}

#[derive(Debug, Default, Clone, PartialEq, FromMeta)]
pub struct StepLimitArgs {
    pub timeout_ms: Option<u64>,
    pub cancellable: Option<bool>,
    // pub cost: Option<StepCost>,
    pub max_result_bytes: Option<u64>,
}

#[derive(Debug, Default, Clone, PartialEq, FromMeta)]
pub struct StepSecurityArgs {
    /// The capability or scope the step needs.
    pub permission: Option<String>,
    pub sensitive_output: Option<bool>,
}

/// Hints for running the step inside a plan.
#[derive(Debug, Default, Clone, PartialEq, FromMeta)]
pub struct StepPlanArgs {
    pub settle_delay_ms: Option<u64>,
    pub screenshot: Option<StepScreenshot>,
    pub changes_ui: Option<bool>,
    pub save_point: Option<StepSavePoint>,
    pub uses_input: Option<bool>,
    pub needs_focus: Option<bool>,
    /// Whether the step needs the human. `None` = `None`.
    pub human_ix: Option<StepHumanIx>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, FromMeta)]
#[darling(rename_all = "snake_case")]
pub enum StepScreenshot {
    None,
    After,
    BeforeAfter,
}

impl StepScreenshot {
    /// The name as written in the tag.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::After => "after",
            Self::BeforeAfter => "before_after",
        }
    }
}

/// What a step asks of the human.
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromMeta)]
#[darling(rename_all = "snake_case")]
pub enum StepHumanIx {
    /// Nothing.
    None,
    /// Tells the human something; no decision is needed.
    Notify,
    /// Needs the human's answer before it can go on.
    Wait,
}

impl StepHumanIx {
    /// The name as written in the tag.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Notify => "notify",
            Self::Wait => "wait",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, FromMeta)]
#[darling(rename_all = "snake_case")]
pub enum StepSavePoint {
    None,
    Marks,
    Requires,
}

impl StepSavePoint {
    /// The name as written in the tag.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Marks => "marks",
            Self::Requires => "requires",
        }
    }
}

#[cfg(test)]
#[path = "step_args_tests.rs"]
mod tests;
