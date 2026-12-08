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
    assert!(s.mcp.http.enabled && !s.mcp.stdio);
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
    assert!(!s.mcp.stdio);
    let path = temp_file(Some("[gui]\nthemes = 1\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("themes"));
}

#[test]
fn the_step_delays_are_unset_by_default_and_can_be_set() {
    let s = Settings::default();
    assert_eq!(
        (s.run.pre_step_delay_ms, s.run.post_step_delay_ms),
        (None, None)
    );
    let path = temp_file(Some(
        "[run]\npre_step_delay_ms = 0\npost_step_delay_ms = 250\n",
    ));
    let s = Settings::load_from(&path).unwrap();
    assert_eq!(
        (s.run.pre_step_delay_ms, s.run.post_step_delay_ms),
        (Some(0), Some(250))
    );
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

#[test]
fn highlight_defaults_are_brand_colours_3_pixels_and_3_seconds() {
    let h = Settings::default().highlight;
    assert_eq!(
        (
            h.border_color.as_str(),
            h.fill_color.as_str(),
            h.label_text_color.as_str(),
            h.label_background_color.as_str()
        ),
        ("", "", "", "")
    );
    assert_eq!((h.border_thickness, h.default_duration_ms), (3, 3000));
    let style = h.style();
    let brand = hf_brand::highlight_defaults();
    assert_eq!(style.border, brand.border);
    assert_eq!(style.fill, brand.fill);
    assert_eq!(style.label_text, brand.label_text);
    assert_eq!(style.label_background, brand.label_background);
    assert_eq!(style.thickness, 3);
    assert_eq!(style.default_duration, std::time::Duration::from_secs(3));
}

#[test]
fn a_configured_highlight_colour_wins_over_the_brand_default() {
    let path = temp_file(Some(
        "[highlight]\nborder_color = \"#00ff00\"\nfill_color = \"#0000FF80\"\nborder_thickness = 5\ndefault_duration_ms = 1500\n",
    ));
    let style = Settings::load_from(&path).unwrap().highlight.style();
    assert_eq!(style.border, [0, 255, 0, 255]);
    assert_eq!(style.fill, [0, 0, 255, 0x80]);
    // Not configured: still the brand default.
    assert_eq!(style.label_text, hf_brand::highlight_defaults().label_text);
    assert_eq!(style.thickness, 5);
    assert_eq!(
        style.default_duration,
        std::time::Duration::from_millis(1500)
    );
}

#[test]
fn parse_color_reads_six_or_eight_hex_characters_only() {
    use hf_config::parse_color;
    assert_eq!(parse_color("#FF6A13"), Some([0xFF, 0x6A, 0x13, 0xFF]));
    assert_eq!(parse_color("#ff6a1380"), Some([0xFF, 0x6A, 0x13, 0x80]));
    for bad in [
        "",
        "FF6A13",
        "#FFF",
        "#GGGGGG",
        "#FF6A13F",
        "#FF6A13FF00",
        "#é6A13",
        "red",
    ] {
        assert_eq!(parse_color(bad), None, "{bad}");
    }
}

#[test]
fn each_bad_highlight_value_names_its_setting_on_load_validate_and_save() {
    let cases = [
        ("border_color = \"red\"", "highlight.border_color"),
        ("fill_color = \"#12\"", "highlight.fill_color"),
        (
            "label_text_color = \"#GGGGGG\"",
            "highlight.label_text_color",
        ),
        (
            "label_background_color = \"nope\"",
            "highlight.label_background_color",
        ),
        ("border_thickness = 0", "highlight.border_thickness"),
        ("border_thickness = 33", "highlight.border_thickness"),
        ("default_duration_ms = 0", "highlight.default_duration_ms"),
        (
            "default_duration_ms = 600001",
            "highlight.default_duration_ms",
        ),
    ];
    for (line, setting) in cases {
        let path = temp_file(Some(&format!("[highlight]\n{line}\n")));
        let msg = Settings::load_from(&path).unwrap_err().to_string();
        assert!(msg.contains(setting), "{line}: {msg}");
    }
    let mut s = Settings::default();
    s.highlight.border_thickness = 0;
    assert!(s
        .validate()
        .unwrap_err()
        .to_string()
        .contains("highlight.border_thickness"));
    let out = temp_file(None);
    assert!(s.save_to(&out).is_err());
    assert!(!out.exists());
}

#[test]
fn highlight_settings_survive_a_save_and_load_and_unknown_keys_are_errors() {
    let path = temp_file(None);
    let mut s = Settings::default();
    s.highlight.border_color = "#112233".into();
    s.highlight.border_thickness = 8;
    s.highlight.default_duration_ms = 250;
    s.save_to(&path).unwrap();
    assert_eq!(Settings::load_from(&path).unwrap().highlight, s.highlight);
    let path = temp_file(Some("[highlight]\ncolour = \"#112233\"\n"));
    assert!(Settings::load_from(&path)
        .unwrap_err()
        .to_string()
        .contains("colour"));
}

#[test]
fn a_settings_file_without_a_highlight_table_gets_the_defaults() {
    let path = temp_file(Some("[gui]\nenabled = true\n"));
    assert_eq!(
        Settings::load_from(&path).unwrap().highlight,
        hf_config::Highlight::default()
    );
}
