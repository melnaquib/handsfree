//! The brand file (`brand/brand.toml`), embedded at build time. App name and licence are not in it:
//! they come from Cargo.

use serde::Deserialize;
use std::sync::OnceLock;

/// The fields handsfree uses; anything missing is empty.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Brand {
    pub app_name: String,
    pub tagline: String,
    pub repository: String,
    pub help: String,
}

/// The parsed brand file.
pub fn brand() -> &'static Brand {
    static BRAND: OnceLock<Brand> = OnceLock::new();
    BRAND.get_or_init(|| {
        toml::from_str(include_str!("../../../brand/brand.toml")).unwrap_or_else(|e| {
            tracing::warn!("brand/brand.toml: {e}");
            Brand::default()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::brand;

    #[test]
    fn the_embedded_brand_file_parses() {
        let b = brand();
        assert!(!b.app_name.is_empty() && !b.tagline.is_empty());
        assert!(b.repository.starts_with("https://") && b.help.starts_with("https://"));
    }
}
