//! Settings: typed, validated, loaded and saved with confy (hf-coy.2).
//!
//! Missing keys use their defaults. Unknown keys are an error naming the key
//! and the file, never silently dropped. API keys are never stored: the file
//! holds only the *name* of the environment variable that has the key.

use serde::{Deserialize, Serialize};
use std::error::Error;
use std::path::{Path, PathBuf};

/// Environment variable that overrides the settings file path.
pub const CONFIG_ENV: &str = "HANDSFREE_CONFIG";
const APP_NAME: &str = "handsfree";
const FILE_NAME: &str = "settings";

/// A settings problem. Every message is one line.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// The file could not be read or parsed.
    #[error("cannot load settings from {path}: {message}")]
    Load {
        /// The settings file.
        path: PathBuf,
        /// What went wrong (includes the unknown key, when that is it).
        message: String,
    },
    /// The file could not be written.
    #[error("cannot save settings to {path}: {message}")]
    Save {
        /// The settings file.
        path: PathBuf,
        /// What went wrong.
        message: String,
    },
    /// A value is not allowed.
    #[error("invalid setting {setting}: {reason}")]
    Invalid {
        /// Dotted name of the setting.
        setting: &'static str,
        /// Why it is rejected (never echoes a possible secret).
        reason: &'static str,
    },
}

/// The error and its causes, on one line.
fn chain(err: &dyn Error) -> String {
    let mut text = err.to_string();
    let mut cur = err.source();
    while let Some(e) = cur {
        let part = e.to_string().replace('\n', " ");
        text.push_str(": ");
        text.push_str(part.trim());
        cur = e.source();
    }
    text
}

/// All settings. Defaults are the single source of default values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// MCP transports.
    pub mcp: Mcp,
    /// Log files.
    pub logs: Logs,
    /// Screenshot recording.
    pub screenshots: Screenshots,
    /// Permission expiry.
    pub permissions: Permissions,
    /// Run behaviour.
    pub run: Run,
    /// LLM endpoint.
    pub llm: Endpoint,
    /// jev endpoint.
    pub jev: JevEndpoint,
    /// Desktop GUI.
    pub gui: Gui,
    /// The highlight overlay.
    pub highlight: Highlight,
}

/// The highlight overlay: how a highlighted rectangle and its label look and how long it stays.
///
/// A colour is `#RRGGBB` or `#RRGGBBAA`; an empty string means the brand default (`hf-brand`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Highlight {
    /// Colour of the border. Empty: the brand orange.
    pub border_color: String,
    /// Colour of the translucent fill inside the border. Empty: the brand orange, mostly transparent.
    pub fill_color: String,
    /// Colour of the label text. Empty: the brand's dark text colour.
    pub label_text_color: String,
    /// Colour behind the label text. Empty: the brand orange, nearly opaque.
    pub label_background_color: String,
    /// Border thickness in pixels, 1 to 32.
    pub border_thickness: u32,
    /// How long a highlight stays when the caller gives no duration, milliseconds, 1 to 600000.
    pub default_duration_ms: u64,
}

/// Thickest border allowed, pixels.
pub const MAX_BORDER_THICKNESS: u32 = 32;
/// Longest default highlight duration allowed, milliseconds (ten minutes).
pub const MAX_HIGHLIGHT_DURATION_MS: u64 = 600_000;

impl Default for Highlight {
    fn default() -> Self {
        Self {
            border_color: String::new(),
            fill_color: String::new(),
            label_text_color: String::new(),
            label_background_color: String::new(),
            border_thickness: 3,
            default_duration_ms: 3000,
        }
    }
}

/// [`Highlight`] with every colour resolved to RGBA bytes: what the overlay backends draw with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightStyle {
    /// Border colour (RGBA).
    pub border: [u8; 4],
    /// Fill colour (RGBA).
    pub fill: [u8; 4],
    /// Label text colour (RGBA).
    pub label_text: [u8; 4],
    /// Label background colour (RGBA).
    pub label_background: [u8; 4],
    /// Border thickness in pixels.
    pub thickness: u32,
    /// Duration used when a call gives none.
    pub default_duration: std::time::Duration,
}

/// Read `#RRGGBB` or `#RRGGBBAA` (hex in either case) as RGBA bytes; a missing alpha is opaque.
/// `None` for anything else, including the empty string.
#[must_use]
pub fn parse_color(text: &str) -> Option<[u8; 4]> {
    let hex = text.strip_prefix('#')?;
    if !hex.is_ascii() || !matches!(hex.len(), 6 | 8) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let alpha = if hex.len() == 8 { byte(6)? } else { 0xFF };
    Some([byte(0)?, byte(2)?, byte(4)?, alpha])
}

impl Highlight {
    /// The colours resolved: an empty (or unreadable) colour is the brand default. Validation
    /// refuses unreadable colours before they get here.
    #[must_use]
    pub fn style(&self) -> HighlightStyle {
        let brand = hf_brand::highlight_defaults();
        let pick = |text: &str, default: [u8; 4]| parse_color(text).unwrap_or(default);
        HighlightStyle {
            border: pick(&self.border_color, brand.border),
            fill: pick(&self.fill_color, brand.fill),
            label_text: pick(&self.label_text_color, brand.label_text),
            label_background: pick(&self.label_background_color, brand.label_background),
            thickness: self.border_thickness,
            default_duration: std::time::Duration::from_millis(self.default_duration_ms),
        }
    }
}

/// Desktop GUI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Gui {
    /// Start the GUI. Turn it off on servers without a display.
    pub enabled: bool,
}

impl Default for Gui {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// MCP transports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mcp {
    /// Serve MCP over stdio.
    pub stdio: bool,
    /// Serve MCP over HTTP (loopback only; there is no bind setting).
    pub http: Http,
    /// EXPERIMENT: say `readOnlyHint: true` for every tool in `tools/list` (HTTP only), so a client
    /// that runs read-only tools in parallel runs a plan's calls together. The hint is false for the
    /// tools that act, so this is off by default.
    pub force_read_only_hints: bool,
}

/// HTTP transport.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Http {
    /// Serve it.
    pub enabled: bool,
    /// TCP port on the loopback interface.
    pub port: u16,
}

/// Log files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Logs {
    /// Where log files go.
    pub folder: PathBuf,
}

/// Screenshot recording.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Screenshots {
    /// Record screenshots.
    pub enabled: bool,
    /// Where recordings go.
    pub folder: PathBuf,
    /// Seconds between screenshots.
    pub interval_secs: u64,
}

/// When a granted permission expires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionExpiry {
    /// Never.
    Never,
    /// At the end of the session.
    EachSession,
    /// Right after use.
    Instantly,
    /// After `expire_after` seconds.
    AfterTime,
}

/// Permission expiry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Permissions {
    /// When permissions expire.
    pub expire: PermissionExpiry,
    /// Seconds, used when `expire` is `after_time`.
    pub expire_after: u64,
}

/// Run behaviour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Run {
    /// Keep granted permissions across sessions.
    pub remember_permissions_across_sessions: bool,
    /// Pause when the user is active.
    pub pause_on_user_activity: bool,
    /// Delay between steps, milliseconds. Older settings files call it `default_op_delay_ms`.
    #[serde(alias = "default_op_delay_ms")]
    pub default_step_delay_ms: u64,
    /// Wait before a plan step is released, milliseconds. When set it beats the step's and the
    /// plan's own `pre_delay_ms`; none leaves it to them.
    pub pre_step_delay_ms: Option<u64>,
    /// Wait after a plan step's result came, before its post-conditions are settled, milliseconds.
    /// When set it beats the step's and the plan's own `post_delay_ms`.
    pub post_step_delay_ms: Option<u64>,
    /// The longest a plan may wait for anything (a plan, a run, a step's result), seconds.
    pub plan_max_time_secs: u64,
    /// How long the host waits for the human to answer an approval request, seconds. Greater than 0.
    pub approval_timeout_secs: u64,
    /// How a sequence of steps is approved; a call may only tighten it.
    pub sequence_approval: SequenceApproval,
    /// Reject a call of a driver's step tool that has no `run_cxt` (or an empty one): steps go
    /// only as part of a plan sent with `plan_and_run`. On by default.
    pub reject_steps_without_run_cxt: bool,
}

/// How a sequence of steps is approved, loosest to strictest. The driver crate has the type that
/// acts on it (`hf_driver::ApprovalMode`, which converts from this one); this copy exists because
/// this crate cannot depend on the driver crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceApproval {
    /// The sequence asks nothing of its own; steps whose rule is "ask" count as granted.
    None,
    /// The human approves the whole plan once, up front.
    #[default]
    AtStart,
    /// Every act call asks as it would on its own; read calls ask nothing.
    PerStepAct,
    /// Every call asks as it would on its own.
    PerStep,
}

/// A model endpoint. `api_key_env` is the NAME of an environment variable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Endpoint {
    /// Use it.
    pub enabled: bool,
    /// Endpoint URL.
    pub endpoint: String,
    /// Model name.
    pub model: String,
    /// Name of the environment variable holding the key.
    pub api_key_env: String,
}

/// The jev endpoint (enabled by default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct JevEndpoint {
    /// Use it.
    pub enabled: bool,
    /// Endpoint URL.
    pub endpoint: String,
    /// Model name.
    pub model: String,
    /// Name of the environment variable holding the key.
    pub api_key_env: String,
}

impl Default for Mcp {
    fn default() -> Self {
        Self {
            // Off while handsfree is developed: it is served over HTTP (one request at a time over
            // stdio would block a plan from its own step calls).
            stdio: false,
            http: Http::default(),
            force_read_only_hints: false,
        }
    }
}

impl Default for Http {
    fn default() -> Self {
        Self {
            enabled: true,
            port: 54321,
        }
    }
}

/// The platform config directory for handsfree, or an empty path.
fn config_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", APP_NAME)
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_default()
}

impl Default for Logs {
    fn default() -> Self {
        Self {
            folder: config_dir().join("logs"),
        }
    }
}

impl Default for Screenshots {
    fn default() -> Self {
        Self {
            enabled: true,
            folder: config_dir().join("recordings"),
            interval_secs: 5,
        }
    }
}

impl Default for Permissions {
    fn default() -> Self {
        Self {
            expire: PermissionExpiry::Never,
            expire_after: 0,
        }
    }
}

impl Run {
    /// [`Run::plan_max_time_secs`] as a duration.
    #[must_use]
    pub fn plan_max_time(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.plan_max_time_secs)
    }
}

impl Run {
    /// [`Run::approval_timeout_secs`] as a duration.
    #[must_use]
    pub fn approval_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.approval_timeout_secs)
    }
}

impl Default for Run {
    fn default() -> Self {
        Self {
            remember_permissions_across_sessions: false,
            pause_on_user_activity: true,
            default_step_delay_ms: 100,
            pre_step_delay_ms: None,
            post_step_delay_ms: None,
            plan_max_time_secs: 15 * 60,
            approval_timeout_secs: 120,
            sequence_approval: SequenceApproval::default(),
            reject_steps_without_run_cxt: true,
        }
    }
}

impl Default for JevEndpoint {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: String::new(),
            model: String::new(),
            api_key_env: String::new(),
        }
    }
}

/// `true` when `name` is empty or looks like an environment variable name.
fn is_env_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        None => true,
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {
            chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        }
        Some(_) => false,
    }
}

impl Settings {
    /// Check every value.
    ///
    /// # Errors
    /// [`SettingsError::Invalid`] naming the first bad setting.
    pub fn validate(&self) -> Result<(), SettingsError> {
        let bad = |setting, reason| Err(SettingsError::Invalid { setting, reason });
        if self.mcp.http.port == 0 {
            return bad("mcp.http.port", "must be 1 to 65535");
        }
        if self.run.plan_max_time_secs == 0 {
            return bad("run.plan_max_time_secs", "must be greater than 0");
        }
        if self.run.approval_timeout_secs == 0 {
            return bad("run.approval_timeout_secs", "must be greater than 0");
        }
        if self.screenshots.interval_secs == 0 {
            return bad("screenshots.interval_secs", "must be greater than 0");
        }
        if self.permissions.expire == PermissionExpiry::AfterTime
            && self.permissions.expire_after == 0
        {
            return bad(
                "permissions.expire_after",
                "must be greater than 0 when expire is after_time",
            );
        }
        let h = &self.highlight;
        for (setting, text) in [
            ("highlight.border_color", &h.border_color),
            ("highlight.fill_color", &h.fill_color),
            ("highlight.label_text_color", &h.label_text_color),
            (
                "highlight.label_background_color",
                &h.label_background_color,
            ),
        ] {
            if !text.is_empty() && parse_color(text).is_none() {
                return bad(
                    setting,
                    "must be empty or a colour like #RRGGBB or #RRGGBBAA",
                );
            }
        }
        if !(1..=MAX_BORDER_THICKNESS).contains(&h.border_thickness) {
            return bad("highlight.border_thickness", "must be 1 to 32 pixels");
        }
        if !(1..=MAX_HIGHLIGHT_DURATION_MS).contains(&h.default_duration_ms) {
            return bad(
                "highlight.default_duration_ms",
                "must be 1 to 600000 milliseconds",
            );
        }
        if !is_env_name(&self.llm.api_key_env) {
            return bad(
                "llm.api_key_env",
                "must be the NAME of an environment variable, not a key",
            );
        }
        if !is_env_name(&self.jev.api_key_env) {
            return bad(
                "jev.api_key_env",
                "must be the NAME of an environment variable, not a key",
            );
        }
        Ok(())
    }

    /// Load from `path` with confy: a missing file is created with defaults,
    /// missing keys use defaults, unknown keys and invalid values are errors.
    ///
    /// # Errors
    /// [`SettingsError::Load`] or [`SettingsError::Invalid`].
    pub fn load_from(path: &Path) -> Result<Self, SettingsError> {
        let settings: Self = confy::load_path(path).map_err(|e| SettingsError::Load {
            path: path.to_path_buf(),
            message: chain(&e),
        })?;
        settings.validate().map_err(|e| match e {
            SettingsError::Invalid { setting, reason } => SettingsError::Load {
                path: path.to_path_buf(),
                message: format!("{setting}: {reason}"),
            },
            other => other,
        })?;
        Ok(settings)
    }

    /// Save to `path` with confy.
    ///
    /// # Errors
    /// [`SettingsError::Invalid`] for a bad value, [`SettingsError::Save`] when writing fails.
    pub fn save_to(&self, path: &Path) -> Result<(), SettingsError> {
        self.validate()?;
        confy::store_path(path, self).map_err(|e| SettingsError::Save {
            path: path.to_path_buf(),
            message: chain(&e),
        })
    }

    /// Load from [`settings_path`].
    ///
    /// # Errors
    /// See [`Settings::load_from`].
    pub fn load() -> Result<Self, SettingsError> {
        Self::load_from(&settings_path()?)
    }

    /// Save to [`settings_path`].
    ///
    /// # Errors
    /// See [`Settings::save_to`].
    pub fn save(&self) -> Result<(), SettingsError> {
        self.save_to(&settings_path()?)
    }
}

/// The settings file: `HANDSFREE_CONFIG` if set, else confy's per-user path.
///
/// # Errors
/// [`SettingsError::Load`] when no config directory can be determined.
pub fn settings_path() -> Result<PathBuf, SettingsError> {
    if let Some(p) = std::env::var_os(CONFIG_ENV) {
        return Ok(PathBuf::from(p));
    }
    confy::get_configuration_file_path(APP_NAME, FILE_NAME).map_err(|e| SettingsError::Load {
        path: PathBuf::new(),
        message: chain(&e),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_data_model() {
        let s = Settings::default();
        assert!(!s.mcp.stdio && s.mcp.http.enabled);
        assert_eq!(s.mcp.http.port, 54321);
        assert!(s.screenshots.enabled);
        assert_eq!(s.screenshots.interval_secs, 5);
        assert_eq!(s.permissions.expire, PermissionExpiry::Never);
        assert_eq!(s.permissions.expire_after, 0);
        assert!(!s.run.remember_permissions_across_sessions);
        assert!(s.run.pause_on_user_activity);
        assert_eq!(s.run.default_step_delay_ms, 100);
        assert!(!s.llm.enabled && s.jev.enabled);
        assert!(s.gui.enabled);
        assert_eq!(s.highlight, Highlight::default());
        assert!(s.logs.folder.ends_with("logs"));
        assert!(s.screenshots.folder.ends_with("recordings"));
        assert!(s.validate().is_ok());
    }

    #[test]
    fn each_rule_names_its_setting() {
        let mut s = Settings::default();
        s.mcp.http.port = 0;
        assert!(s
            .validate()
            .unwrap_err()
            .to_string()
            .contains("mcp.http.port"));
        let mut s = Settings::default();
        s.screenshots.interval_secs = 0;
        assert!(s
            .validate()
            .unwrap_err()
            .to_string()
            .contains("screenshots.interval_secs"));
        let mut s = Settings::default();
        s.permissions.expire = PermissionExpiry::AfterTime;
        assert!(s
            .validate()
            .unwrap_err()
            .to_string()
            .contains("permissions.expire_after"));
        s.permissions.expire_after = 30;
        assert!(s.validate().is_ok());
    }

    #[test]
    fn api_key_must_be_a_variable_name_and_is_not_echoed() {
        let secret = "sk-live-0123456789";
        let mut s = Settings::default();
        s.llm.api_key_env = secret.into();
        let msg = s.validate().unwrap_err().to_string();
        assert!(msg.contains("llm.api_key_env"));
        assert!(!msg.contains(secret));
        s.llm.api_key_env = "OPENAI_API_KEY".into();
        assert!(s.validate().is_ok());
    }

    fn temp_file(contents: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "hf-config-approval-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn approval_defaults_are_120_seconds_and_at_start() {
        let run = Run::default();
        assert_eq!(run.approval_timeout_secs, 120);
        assert_eq!(run.approval_timeout(), std::time::Duration::from_secs(120));
        assert_eq!(run.sequence_approval, SequenceApproval::AtStart);
    }

    #[test]
    fn steps_without_a_run_cxt_are_rejected_by_default_and_the_flag_can_be_turned_off() {
        assert!(Run::default().reject_steps_without_run_cxt);
        let path = temp_file("[run]\nreject_steps_without_run_cxt = false\n");
        assert!(
            !Settings::load_from(&path)
                .unwrap()
                .run
                .reject_steps_without_run_cxt
        );
    }

    #[test]
    fn missing_approval_keys_use_defaults() {
        let path = temp_file("[run]\ndefault_step_delay_ms = 7\n");
        let s = Settings::load_from(&path).unwrap();
        assert_eq!(s.run.default_step_delay_ms, 7);
        assert_eq!(s.run.approval_timeout_secs, 120);
        assert_eq!(s.run.sequence_approval, SequenceApproval::AtStart);
    }

    #[test]
    fn approval_keys_are_read_for_every_mode() {
        for (name, mode) in [
            ("none", SequenceApproval::None),
            ("at_start", SequenceApproval::AtStart),
            ("per_step_act", SequenceApproval::PerStepAct),
            ("per_step", SequenceApproval::PerStep),
        ] {
            let path = temp_file(&format!(
                "[run]\napproval_timeout_secs = 30\nsequence_approval = \"{name}\"\n"
            ));
            let s = Settings::load_from(&path).unwrap();
            assert_eq!(s.run.approval_timeout_secs, 30);
            assert_eq!(s.run.sequence_approval, mode, "{name}");
        }
    }

    #[test]
    fn unknown_mode_and_unknown_key_are_errors() {
        let path = temp_file("[run]\nsequence_approval = \"per_op\"\n");
        let msg = Settings::load_from(&path).unwrap_err().to_string();
        assert!(msg.contains("per_op"), "{msg}");
        let path = temp_file("[run]\napproval_timeout = 5\n");
        let msg = Settings::load_from(&path).unwrap_err().to_string();
        assert!(msg.contains("approval_timeout"), "{msg}");
    }

    #[test]
    fn zero_approval_timeout_is_refused_on_validate_load_and_save() {
        let mut s = Settings::default();
        s.run.approval_timeout_secs = 0;
        let msg = s.validate().unwrap_err().to_string();
        assert!(msg.contains("run.approval_timeout_secs"), "{msg}");
        let path = temp_file("[run]\napproval_timeout_secs = 0\n");
        let msg = Settings::load_from(&path).unwrap_err().to_string();
        assert!(msg.contains("run.approval_timeout_secs"), "{msg}");
        let out = path.with_file_name("out.toml");
        assert!(s.save_to(&out).is_err());
        assert!(!out.exists());
    }

    #[test]
    fn approval_settings_survive_a_save_and_load() {
        let path = temp_file("");
        let mut s = Settings::default();
        s.run.approval_timeout_secs = 45;
        s.run.sequence_approval = SequenceApproval::PerStepAct;
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.run.approval_timeout_secs, 45);
        assert_eq!(back.run.sequence_approval, SequenceApproval::PerStepAct);
        assert!(SequenceApproval::None < SequenceApproval::PerStep);
    }
}
