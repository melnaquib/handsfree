use super::*;
use crate::highlight::tests::Recorder;

/// A fresh empty directory under the system temp dir, removed on drop.
struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("hf-doctor-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn data_home_prefers_xdg_then_home_and_ignores_empty() {
    assert_eq!(data_home(Some("/x"), Some("/h")), Some(PathBuf::from("/x")));
    assert_eq!(
        data_home(None, Some("/h")),
        Some(PathBuf::from("/h/.local/share"))
    );
    assert_eq!(
        data_home(Some(""), Some("/h")),
        Some(PathBuf::from("/h/.local/share"))
    );
    assert_eq!(data_home(None, None), None);
    assert_eq!(data_home(Some(""), Some("")), None);
}

#[test]
fn install_writes_both_files_and_asks_to_enable() {
    let tmp = Tmp::new("fresh");
    let rec = Recorder::ok();
    let report = install_extension(&tmp.0, &&rec, Some("x11")).unwrap();
    let dir = tmp.0.join("gnome-shell/extensions").join(EXTENSION_UUID);
    assert_eq!(report.dir, dir);
    assert!(report.changed && report.enabled && !report.wayland);
    assert_eq!(
        std::fs::read_to_string(dir.join("extension.js")).unwrap(),
        EXTENSION_JS
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("metadata.json")).unwrap(),
        METADATA_JSON
    );
    let calls = rec.calls.lock().unwrap();
    assert_eq!(calls[0].0, "gnome-extensions");
    assert_eq!(
        calls[0].1,
        vec!["enable".to_string(), EXTENSION_UUID.to_string()]
    );
}

#[test]
fn a_second_run_changes_nothing() {
    let tmp = Tmp::new("twice");
    let rec = Recorder::ok();
    assert!(install_extension(&tmp.0, &&rec, None).unwrap().changed);
    let second = install_extension(&tmp.0, &&rec, None).unwrap();
    assert!(!second.changed);
    assert!(second.to_string().contains("already installed"));
}

#[test]
fn a_changed_file_is_rewritten() {
    let tmp = Tmp::new("stale");
    let rec = Recorder::ok();
    let report = install_extension(&tmp.0, &&rec, None).unwrap();
    std::fs::write(report.dir.join("extension.js"), "old").unwrap();
    assert!(install_extension(&tmp.0, &&rec, None).unwrap().changed);
    assert_eq!(
        std::fs::read_to_string(report.dir.join("extension.js")).unwrap(),
        EXTENSION_JS
    );
}

#[test]
fn a_failed_enable_is_reported_not_fatal_and_wayland_gets_the_logout_note() {
    let tmp = Tmp::new("wayland");
    let rec = Recorder::failing("Extension does not exist");
    let report = install_extension(&tmp.0, &&rec, Some("wayland")).unwrap();
    assert!(report.changed && !report.enabled && report.wayland);
    let text = report.to_string();
    assert!(text.contains("log out and in"));
    assert!(text.contains(&format!("gnome-extensions enable {EXTENSION_UUID}")));
}

#[test]
fn an_unwritable_target_is_an_error_naming_the_path() {
    let tmp = Tmp::new("blocked");
    // A file where the directory must go.
    std::fs::write(tmp.0.join("gnome-shell"), "x").unwrap();
    let rec = Recorder::ok();
    let err = install_extension(&tmp.0, &&rec, None).unwrap_err();
    assert!(matches!(err, DoctorError::Write { .. }));
    assert!(err.to_string().contains("gnome-shell"));
}
