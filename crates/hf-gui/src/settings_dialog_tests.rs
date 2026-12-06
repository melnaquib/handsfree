use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

fn temp_path() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "hf-dialog-test-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("settings.toml")
}

#[test]
fn valid_change_is_saved_and_reloaded() {
    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    dlg.draft.mcp.http.port = 54400;
    dlg.shots_folder = "/tmp/hf-shots".into();
    dlg.try_save().unwrap();
    let saved = Settings::load_from(&path).unwrap();
    assert_eq!(saved.mcp.http.port, 54400);
    assert_eq!(saved.screenshots.folder, PathBuf::from("/tmp/hf-shots"));
}

#[test]
fn approval_settings_are_saved_and_a_zero_timeout_is_refused() {
    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    dlg.draft.run.approval_timeout_secs = 30;
    dlg.draft.run.sequence_approval = SequenceApproval::PerStepAct;
    dlg.try_save().unwrap();
    let saved = Settings::load_from(&path).unwrap();
    assert_eq!(saved.run.approval_timeout_secs, 30);
    assert_eq!(saved.run.sequence_approval, SequenceApproval::PerStepAct);

    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    dlg.draft.run.approval_timeout_secs = 0;
    assert!(dlg.try_save().is_err());
    assert!(!path.exists(), "file must not be written");
    let msg = dlg.error().unwrap();
    assert!(msg.contains("run.approval_timeout_secs"), "{msg}");
}

#[test]
fn highlight_settings_are_saved_and_a_bad_colour_is_refused() {
    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    dlg.draft.highlight.border_color = "#00FF00".into();
    dlg.draft.highlight.border_thickness = 6;
    dlg.draft.highlight.default_duration_ms = 1200;
    dlg.try_save().unwrap();
    let saved = Settings::load_from(&path).unwrap();
    assert_eq!(saved.highlight.border_color, "#00FF00");
    assert_eq!(saved.highlight.border_thickness, 6);
    assert_eq!(saved.highlight.default_duration_ms, 1200);

    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    dlg.draft.highlight.border_color = "orange".into();
    assert!(dlg.try_save().is_err());
    assert!(!path.exists(), "file must not be written");
    let msg = dlg.error().unwrap();
    assert!(msg.contains("highlight.border_color"), "{msg}");
}

#[test]
fn invalid_values_are_refused_and_nothing_is_written() {
    let secret = "sk-live-abcdef-0123";
    let cases: [fn(&mut Settings, &str); 3] = [
        |s, _| s.mcp.http.port = 0,
        |s, _| s.permissions.expire = PermissionExpiry::AfterTime,
        |s, key| s.llm.api_key_env = key.to_string(),
    ];
    for apply in cases {
        let path = temp_path();
        let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
        apply(&mut dlg.draft, secret);
        assert!(dlg.try_save().is_err());
        assert!(!path.exists(), "file must not be written");
        let msg = dlg.error().unwrap();
        assert!(!msg.contains(secret), "{msg}");
        assert!(msg.contains("invalid setting"), "{msg}");
    }
}

#[test]
fn every_group_and_setting_is_shown_on_its_tab() {
    let tabs: [&[&str]; 4] = [
        &[
            "MCP",
            "GUI",
            "Serve MCP over stdio",
            "Serve MCP over HTTP",
            "HTTP port (loopback only)",
            "Start the GUI",
            "Highlight",
            "Highlight border colour",
            "Highlight fill colour",
            "Highlight label text colour",
            "Highlight label background colour",
            "Highlight border thickness (px)",
            "Highlight default duration (ms)",
        ],
        &[
            "Logs",
            "Screenshots",
            "Log folder",
            "Screenshots enabled",
            "Screenshot folder",
            "Screenshot interval (s)",
        ],
        &[
            "Permissions",
            "Run",
            "Permissions expire",
            "Expire after (s)",
            "Remember permissions across sessions",
            "Pause on user activity",
            "Default step delay (ms)",
            "Approval timeout (s)",
            "Sequence approval",
        ],
        &[
            "LLM",
            "jev",
            "LLM enabled",
            "LLM endpoint",
            "LLM model",
            "LLM API key variable name",
            "jev enabled",
            "jev endpoint",
            "jev model",
            "jev API key variable name",
        ],
    ];
    for (index, labels) in tabs.iter().enumerate() {
        let mut dlg = SettingsDialog::new(&Settings::default(), temp_path());
        dlg.tab = index;
        let harness = Harness::new_ui(|ui| {
            dlg.ui(ui);
        });
        for label in labels.iter().chain(&["Save", "Apply", "Reset", "Cancel"]) {
            assert!(
                harness.query_all_by_label(label).next().is_some(),
                "{label}"
            );
        }
    }
}

#[test]
fn cancel_closes_without_writing() {
    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    let mut last = DialogEvent::None;
    let mut harness = Harness::new_ui(|ui| {
        let ev = dlg.ui(ui);
        if ev != DialogEvent::None {
            last = ev;
        }
    });
    harness.get_by_label("Cancel").click();
    harness.run();
    drop(harness);
    assert_eq!(last, DialogEvent::Cancelled);
    assert!(!path.exists());
}

#[test]
fn apply_saves_and_stays_open_and_reset_goes_back_to_what_is_saved() {
    let path = temp_path();
    let mut dlg = SettingsDialog::new(&Settings::default(), path.clone());
    dlg.draft.mcp.http.port = 54401;
    let mut harness = Harness::new_ui(|ui| {
        assert_eq!(dlg.ui(ui), DialogEvent::None);
    });
    harness.get_by_label("Apply").click();
    harness.run();
    drop(harness);
    assert_eq!(Settings::load_from(&path).unwrap().mcp.http.port, 54401);
    dlg.draft.mcp.http.port = 54402;
    dlg.reset();
    assert_eq!(dlg.draft.mcp.http.port, 54401);
}
