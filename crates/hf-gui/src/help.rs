//! Help: open the user docs (docs/help/README.md) or the project help URL.
//! Only those two targets are ever opened. Tests use a fake [`Opener`].

use std::fmt::Debug;
use std::path::PathBuf;

/// Opens a file path or URL with the system default program.
pub trait Opener: Debug {
    /// Open `target`.
    ///
    /// # Errors
    /// A short message when it cannot be opened.
    fn open(&self, target: &str) -> Result<(), String>;
}

/// Uses the `opener` crate.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open(&self, target: &str) -> Result<(), String> {
        let result = if target.starts_with("http://") || target.starts_with("https://") {
            opener::open_browser(target)
        } else {
            opener::open(target)
        };
        result.map_err(|e| e.to_string())
    }
}

const LOCAL_DOCS: &str = "docs/help/README.md";

/// The first existing `<dir>/docs/help/README.md`, else the project help URL.
#[must_use]
pub fn resolve_help(search_dirs: &[PathBuf], repository: &str) -> String {
    for dir in search_dirs {
        let candidate = dir.join(LOCAL_DOCS);
        if candidate.is_file() {
            return candidate.to_string_lossy().into_owned();
        }
    }
    format!("{}/tree/main/docs/help", repository.trim_end_matches('/'))
}

/// Directories searched for local docs: the working directory, the
/// executable's directory, and two levels above it (a cargo target dir).
#[must_use]
pub fn default_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd);
    }
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(PathBuf::from))
    {
        dirs.push(exe_dir.clone());
        if let Some(up1) = exe_dir.parent() {
            dirs.push(up1.to_path_buf());
            if let Some(up2) = up1.parent() {
                dirs.push(up2.to_path_buf());
            }
        }
    }
    dirs
}

/// Resolve and open the help target; returns what was opened.
///
/// # Errors
/// The opener's message.
pub fn open_help(
    opener: &dyn Opener,
    search_dirs: &[PathBuf],
    repository: &str,
) -> Result<String, String> {
    let target = resolve_help(search_dirs, repository);
    opener.open(&target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Debug, Default)]
    struct Fake {
        opened: RefCell<Vec<String>>,
        fail: bool,
    }
    impl Opener for Fake {
        fn open(&self, target: &str) -> Result<(), String> {
            if self.fail {
                return Err("no opener".into());
            }
            self.opened.borrow_mut().push(target.to_string());
            Ok(())
        }
    }

    fn temp_docs() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hf-help-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("docs/help")).unwrap();
        std::fs::write(dir.join("docs/help/README.md"), "# Handsfree").unwrap();
        dir
    }

    #[test]
    fn local_docs_are_preferred() {
        let dir = temp_docs();
        let fake = Fake::default();
        let got = open_help(
            &fake,
            &[PathBuf::from("/nonexistent"), dir.clone()],
            "https://x.example/r",
        )
        .unwrap();
        assert_eq!(got, dir.join("docs/help/README.md").to_string_lossy());
        assert_eq!(fake.opened.borrow().len(), 1);
    }

    #[test]
    fn url_is_the_fallback() {
        let fake = Fake::default();
        let got = open_help(
            &fake,
            &[PathBuf::from("/nonexistent")],
            "https://x.example/r/",
        )
        .unwrap();
        assert_eq!(got, "https://x.example/r/tree/main/docs/help");
        assert_eq!(fake.opened.borrow()[0], got);
    }

    #[test]
    fn opener_error_is_returned() {
        let fake = Fake {
            fail: true,
            ..Fake::default()
        };
        assert_eq!(
            open_help(&fake, &[], "https://x.example/r").unwrap_err(),
            "no opener"
        );
    }
}
