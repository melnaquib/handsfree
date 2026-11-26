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

/// Run-control icons (32x32 RGBA PNGs), made by `brand/make_control_icons.py`.
pub const RECORD_PNG: &[u8] = include_bytes!(concat!(
    env!("WORKSPACE_ROOT"),
    "/brand/png/handsfree_ctl_record_32.png"
));
/// See [`RECORD_PNG`].
pub const PAUSE_PNG: &[u8] = include_bytes!(concat!(
    env!("WORKSPACE_ROOT"),
    "/brand/png/handsfree_ctl_pause_32.png"
));
/// See [`RECORD_PNG`].
pub const STOP_PNG: &[u8] = include_bytes!(concat!(
    env!("WORKSPACE_ROOT"),
    "/brand/png/handsfree_ctl_stop_32.png"
));
/// See [`RECORD_PNG`].
pub const RESET_PNG: &[u8] = include_bytes!(concat!(
    env!("WORKSPACE_ROOT"),
    "/brand/png/handsfree_ctl_reset_32.png"
));

#[cfg(test)]
mod tests {
    use super::{BRAND, ICON_PNG, PAUSE_PNG, RECORD_PNG, RESET_PNG, STOP_PNG};

    #[test]
    fn the_embedded_brand_file_parses() {
        assert!(!BRAND.app_name.is_empty() && !BRAND.tagline.is_empty());
        for png in [ICON_PNG, RECORD_PNG, PAUSE_PNG, STOP_PNG, RESET_PNG] {
            assert!(png.starts_with(b"\x89PNG"));
        }
        assert!(BRAND.repository.starts_with("https://") && BRAND.help.starts_with("https://"));
    }
}
