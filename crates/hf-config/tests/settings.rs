//! Load and save with confy, on temp files only (never the user's real file).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hf_config::{PermissionExpiry, Settings};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

fn temp_file(content: Option<&str>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "hf-settings-test-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    if let Some(c) = content {
        std::fs::write(&path, c).unwrap();
    }
    path
}

#[test]
fn missing_file_gives_defaults_and_creates_it() {
    let path = temp_file(None);
    assert!(!path.exists());
    let s = Settings::load_from(&path).unwrap();
    assert_eq!(s, Settings::default());
    assert!(path.exists());
}

#[test]
fn empty_file_gives_defaults() {
    let path = temp_file(Some(""));
    assert_eq!(Settings::load_from(&path).unwrap(), Settings::default());
}

#[test]
fn partial_file_keeps_other_defaults() {
    let path = temp_file(Some("[mcp.http]\nport = 54400\n"));
    let s = Settings::load_from(&path).unwrap();
    assert_eq!(s.mcp.http.port, 54400);
    assert!(s.mcp.http.enabled && s.mcp.stdio);
    assert_eq!(s.run, Settings::default().run);
}

#[test]
fn round_trip_save_then_load() {
    let path = temp_file(None);
    let mut s = Settings::default();
    s.mcp.http.enabled = false;
    s.permissions.expire = PermissionExpiry::AfterTime;
    s.permissions.expire_after = 90;
    s.llm.api_key_env = "MY_KEY_VAR".into();
    s.save_to(&path).unwrap();
    assert_eq!(Settings::load_from(&path).unwrap(), s);
}

#[test]
fn unknown_key_is_reported_with_key_and_file() {
    let path = temp_file(Some("[mcp]\nbogus = 1\n"));
    let msg = Settings::load_from(&path).unwrap_err().to_string();
    assert!(msg.contains("bogus"), "{msg}");
    assert!(msg.contains(path.to_str().unwrap()), "{msg}");
    assert!(!msg.contains('\n'));
}

#[test]
fn unknown_top_level_group_is_reported() {
    let path = temp_file(Some("[nope]\nx = 1\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("nope"));
}

#[test]
fn invalid_values_name_the_setting() {
    let path = temp_file(Some("[mcp.http]\nport = 0\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("mcp.http.port"));
    let path = temp_file(Some("[permissions]\nexpire = \"after_time\"\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("permissions.expire_after"));
    let path = temp_file(Some("[jev]\napi_key_env = \"sk-abc-123\"\n"));
    let msg = Settings::load_from(&path).unwrap_err().to_string();
    assert!(msg.contains("jev.api_key_env"), "{msg}");
}

#[test]
fn invalid_settings_are_not_saved() {
    let path = temp_file(None);
    let mut s = Settings::default();
    s.mcp.http.port = 0;
    assert!(s.save_to(&path).is_err());
    assert!(!path.exists());
}

#[test]
fn gui_setting_defaults_on_and_can_be_turned_off() {
    assert!(Settings::default().gui.enabled);
    let path = temp_file(Some("[gui]\nenabled = false\n"));
    let s = Settings::load_from(&path).unwrap();
    assert!(!s.gui.enabled);
    assert!(s.mcp.stdio);
    let path = temp_file(Some("[gui]\nthemes = 1\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("themes"));
}

#[test]
fn plan_max_time_defaults_to_15_minutes_and_must_be_positive() {
    let s = Settings::default();
    assert_eq!(s.run.plan_max_time_secs, 900);
    assert_eq!(s.run.plan_max_time(), std::time::Duration::from_secs(900));
    let path = temp_file(Some("[run]\nplan_max_time_secs = 60\n"));
    assert_eq!(
        Settings::load_from(&path).unwrap().run.plan_max_time_secs,
        60
    );
    let path = temp_file(Some("[run]\nplan_max_time_secs = 0\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("plan_max_time_secs"));
}
