//! The project brand (`brand/brand.toml`), embedded at build time and shared by every crate.
//! App name and licence are not in it: they come from Cargo.

use serde::Deserialize;
use std::sync::LazyLock;

/// The brand fields handsfree uses; anything missing is empty.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Brand {
    pub app_name: String,
    pub tagline: String,
    pub repository: String,
    pub help: String,
}

/// The brand, parsed on first use. A test guarantees the embedded file parses.
pub static BRAND: LazyLock<Brand> = LazyLock::new(|| {
    toml::from_str(include_str!(concat!(
        env!("WORKSPACE_ROOT"),
        "/brand/brand.toml"
    )))
    .unwrap_or_default()
});

/// The app icon: a 64x64 RGBA PNG.
pub const ICON_PNG: &[u8] = include_bytes!(concat!(
    env!("WORKSPACE_ROOT"),
    "/brand/png/handsfree_square_64.png"
));

/// The colours of the brand theme (`brand/themes/handsfree.toml`) that the highlight overlay uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightColors {
    /// The border of a highlighted rectangle (RGBA): the brand orange.
    pub border: [u8; 4],
    /// The translucent fill inside the border (RGBA): the brand orange, mostly transparent.
    pub fill: [u8; 4],
    /// Text on a label (RGBA): the brand's dark text colour on the orange.
    pub label_text: [u8; 4],
    /// The label background (RGBA): the brand orange, nearly opaque.
    pub label_background: [u8; 4],
}

/// Alpha of the fill inside the border (about 19 percent).
const FILL_ALPHA: u8 = 0x30;
/// Alpha of the label background (about 95 percent).
const LABEL_ALPHA: u8 = 0xF2;
/// Used when the theme file cannot be read: the brand orange and its dark text.
const FALLBACK_PRIMARY: [u8; 3] = [0xFF, 0x6A, 0x13];
const FALLBACK_ON_PRIMARY: [u8; 3] = [0x1A, 0x1A, 0x1A];

/// The embedded theme file.
const THEME: &str = include_str!(concat!(
    env!("WORKSPACE_ROOT"),
    "/brand/themes/handsfree.toml"
));

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Theme {
    colors: ThemeColors,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct ThemeColors {
    primary: String,
    dark: ThemeMode,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct ThemeMode {
    on_primary: String,
}

/// `#RRGGBB` to its bytes.
fn rgb(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// The brand colours for the highlight overlay, from the embedded theme. They are the defaults of
/// the highlight settings: a user's own colour wins over them.
#[must_use]
pub fn highlight_defaults() -> HighlightColors {
    colors_from(THEME)
}

/// [`highlight_defaults`] for the given theme text; unreadable parts fall back to the brand orange.
fn colors_from(theme: &str) -> HighlightColors {
    let theme: Theme = toml::from_str(theme).unwrap_or_default();
    let [r, g, b] = rgb(&theme.colors.primary).unwrap_or(FALLBACK_PRIMARY);
    let [tr, tg, tb] = rgb(&theme.colors.dark.on_primary).unwrap_or(FALLBACK_ON_PRIMARY);
    HighlightColors {
        border: [r, g, b, 0xFF],
        fill: [r, g, b, FILL_ALPHA],
        label_text: [tr, tg, tb, 0xFF],
        label_background: [r, g, b, LABEL_ALPHA],
    }
}

#[cfg(test)]
mod tests {
    use super::{colors_from, highlight_defaults, rgb, BRAND, ICON_PNG, THEME};

    #[test]
    fn the_embedded_brand_file_parses() {
        assert!(!BRAND.app_name.is_empty() && !BRAND.tagline.is_empty());
        assert!(ICON_PNG.starts_with(b"\x89PNG"));
        assert!(BRAND.repository.starts_with("https://") && BRAND.help.starts_with("https://"));
    }

    #[test]
    fn the_highlight_defaults_are_the_brand_orange_and_its_dark_text() {
        let c = highlight_defaults();
        assert_eq!(c.border, [0xFF, 0x6A, 0x13, 0xFF]);
        assert_eq!(c.fill, [0xFF, 0x6A, 0x13, 0x30]);
        assert_eq!(c.label_background, [0xFF, 0x6A, 0x13, 0xF2]);
        assert_eq!(c.label_text, [0x1A, 0x1A, 0x1A, 0xFF]);
    }

    #[test]
    fn the_defaults_follow_the_theme_file() {
        // The embedded theme is read, not the fallback: a changed theme changes the colours.
        assert!(THEME.contains("#FF6A13"));
        let c = colors_from(
            "[colors]\nprimary = \"#102030\"\n[colors.dark]\non_primary = \"#FFFFFF\"\n",
        );
        assert_eq!(c.border, [0x10, 0x20, 0x30, 0xFF]);
        assert_eq!(c.label_text, [0xFF, 0xFF, 0xFF, 0xFF]);
        // A broken theme falls back to the brand orange.
        assert_eq!(colors_from("not toml {").border, [0xFF, 0x6A, 0x13, 0xFF]);
    }

    #[test]
    fn rgb_reads_only_a_hash_and_six_hex_digits() {
        assert_eq!(rgb("#FF6A13"), Some([0xFF, 0x6A, 0x13]));
        assert_eq!(rgb("FF6A13"), None);
        assert_eq!(rgb("#FF6A1"), None);
        assert_eq!(rgb("#GG6A13"), None);
        assert_eq!(rgb("#é6A13"), None);
    }
}
