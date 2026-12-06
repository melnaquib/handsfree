//! `handsfree doctor`: installs the GNOME Shell highlight extension that is embedded in this
//! binary into the per-user extensions directory and asks GNOME to enable it.
//!
//! The doctor does this one job today. It writes a file only when its content differs, so running
//! it twice changes nothing the second time.

use crate::highlight::{CommandRunner, SystemRunner};
use std::fmt;
use std::path::{Path, PathBuf};

/// The extension uuid, also the name of its directory.
pub const EXTENSION_UUID: &str = "handsfree-highlight@melnaquib.github.io";
/// The embedded `metadata.json`.
pub const METADATA_JSON: &str = include_str!("../extension/metadata.json");
/// The embedded `extension.js`.
pub const EXTENSION_JS: &str = include_str!("../extension/extension.js");

/// Why the doctor could not finish.
#[derive(Debug, thiserror::Error)]
pub enum DoctorError {
    /// Neither `XDG_DATA_HOME` nor `HOME` is set.
    #[error("cannot find the user data directory: set XDG_DATA_HOME or HOME")]
    NoDataHome,
    /// An extension file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file or directory.
        path: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
}

/// What the doctor did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    /// Where the extension lives.
    pub dir: PathBuf,
    /// At least one file was written (false when everything was already installed).
    pub changed: bool,
    /// `gnome-extensions enable` succeeded. On a fresh install it usually fails until the next
    /// log in, because the Shell only scans the extensions directory at start.
    pub enabled: bool,
    /// The session is Wayland, where the Shell cannot be restarted in place.
    pub wayland: bool,
}

impl fmt::Display for DoctorReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.changed {
            writeln!(
                f,
                "Installed the highlight extension in {}",
                self.dir.display()
            )?;
        } else {
            writeln!(
                f,
                "The highlight extension is already installed in {}",
                self.dir.display()
            )?;
        }
        if self.enabled {
            writeln!(f, "The extension is enabled.")?;
        } else {
            writeln!(
                f,
                "Could not enable it yet. After the next log in run: gnome-extensions enable {EXTENSION_UUID}"
            )?;
        }
        if self.wayland && (self.changed || !self.enabled) {
            writeln!(
                f,
                "On Wayland, log out and in once so GNOME Shell finds the extension."
            )?;
        }
        Ok(())
    }
}

/// The per-user data directory: `XDG_DATA_HOME`, else `$HOME/.local/share`. Empty values count as
/// unset.
#[must_use]
pub fn data_home(xdg_data_home: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    match (
        xdg_data_home.filter(|s| !s.is_empty()),
        home.filter(|s| !s.is_empty()),
    ) {
        (Some(xdg), _) => Some(PathBuf::from(xdg)),
        (None, Some(home)) => Some(Path::new(home).join(".local/share")),
        (None, None) => None,
    }
}

/// `<data_home>/gnome-shell/extensions/<uuid>`.
#[must_use]
pub fn extension_dir(data_home: &Path) -> PathBuf {
    data_home
        .join("gnome-shell/extensions")
        .join(EXTENSION_UUID)
}

/// Write `contents` to `path` unless it already holds exactly that. Returns whether it wrote.
fn write_if_changed(path: &Path, contents: &str) -> Result<bool, DoctorError> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == contents) {
        return Ok(false);
    }
    std::fs::write(path, contents).map_err(|source| DoctorError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(true)
}

/// Install the embedded extension under `data_home` and ask `runner` to enable it.
///
/// `session_type` is `XDG_SESSION_TYPE`; it only decides whether the report mentions logging out.
///
/// # Errors
/// [`DoctorError::Write`] when a file or directory cannot be written. A failed enable is not an
/// error: it is reported in [`DoctorReport::enabled`].
pub fn install_extension(
    data_home: &Path,
    runner: &dyn CommandRunner,
    session_type: Option<&str>,
) -> Result<DoctorReport, DoctorError> {
    let dir = extension_dir(data_home);
    std::fs::create_dir_all(&dir).map_err(|source| DoctorError::Write {
        path: dir.clone(),
        source,
    })?;
    let mut changed = write_if_changed(&dir.join("metadata.json"), METADATA_JSON)?;
    changed |= write_if_changed(&dir.join("extension.js"), EXTENSION_JS)?;
    let enabled = runner
        .run(
            "gnome-extensions",
            &["enable".to_string(), EXTENSION_UUID.to_string()],
        )
        .is_ok();
    Ok(DoctorReport {
        dir,
        changed,
        enabled,
        wayland: session_type.is_some_and(|s| s.eq_ignore_ascii_case("wayland")),
    })
}

/// The doctor as the command line runs it: reads the environment and enables through the
/// `gnome-extensions` tool.
///
/// # Errors
/// [`DoctorError`] from [`data_home`] and [`install_extension`].
pub fn run_doctor() -> Result<DoctorReport, DoctorError> {
    let xdg = std::env::var("XDG_DATA_HOME").ok();
    let home = std::env::var("HOME").ok();
    let session = std::env::var("XDG_SESSION_TYPE").ok();
    let base = data_home(xdg.as_deref(), home.as_deref()).ok_or(DoctorError::NoDataHome)?;
    install_extension(&base, &SystemRunner, session.as_deref())
}

#[cfg(test)]
#[path = "doctor_tests.rs"]
mod tests;
