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

#[cfg(test)]
mod tests {
    use super::{BRAND, ICON_PNG};

    #[test]
    fn the_embedded_brand_file_parses() {
        assert!(!BRAND.app_name.is_empty() && !BRAND.tagline.is_empty());
        assert!(ICON_PNG.starts_with(b"\x89PNG"));
        assert!(BRAND.repository.starts_with("https://") && BRAND.help.starts_with("https://"));
    }
}
