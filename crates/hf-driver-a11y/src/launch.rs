//! Launching programs and opening files or URLs. There is no shell: a program is started directly
//! with its arguments as separate literal values, and a file or URL goes to the default handler
//! through `opener`. Nothing here interprets a command line.

use std::process::{Command, Stdio};

use crate::error::ActionError;

/// Longest program, target or argument list (in characters) that is shown whole for approval. A
/// longer one is refused rather than shortened: the human must see what will run.
const MAX_SHOWN: usize = 4096;

/// A name must be present, free of NUL, and not look like an option (a leading `-` would let a
/// value change how the handler behaves).
pub(crate) fn check_name(what: &str, value: &str) -> Result<(), ActionError> {
    if value.chars().count() > MAX_SHOWN {
        return Err(ActionError::Refused(format!(
            "{what} is too long to show for approval"
        )));
    }
    if value.is_empty() {
        return Err(ActionError::Refused(format!("empty {what}")));
    }
    if value.contains('\0') {
        return Err(ActionError::Refused(format!("{what} contains a NUL byte")));
    }
    if value.starts_with('-') {
        return Err(ActionError::Refused(format!(
            "{what} must not start with '-'"
        )));
    }
    Ok(())
}

/// The checks a launch must pass before anyone is asked.
pub(crate) fn check_launch(program: &str, args: &[String]) -> Result<(), ActionError> {
    check_name("program", program)?;
    let total: usize = args.iter().map(|a| a.chars().count()).sum();
    if total > MAX_SHOWN {
        return Err(ActionError::Refused(
            "arguments are too long to show for approval".into(),
        ));
    }
    if args.iter().any(|a| a.contains('\0')) {
        return Err(ActionError::Refused("argument contains a NUL byte".into()));
    }
    Ok(())
}

/// Starts `program` with literal `args`; returns the process id. Standard streams are closed and
/// the child is reaped on a helper thread.
pub(crate) fn launch(program: &str, args: &[String]) -> Result<u32, ActionError> {
    check_launch(program, args)?;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| ActionError::Refused(format!("could not start the program: {e}")))?;
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}

/// Opens a file or URL with its default handler.
pub(crate) fn open(target: &str) -> Result<(), ActionError> {
    check_name("target", target)?;
    opener::open(target)
        .map_err(|e| ActionError::Refused(format!("could not open the target: {e}")))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn names_are_checked() {
        assert!(check_name("program", "firefox").is_ok());
        for bad in ["", "-x", "a\0b"] {
            assert!(check_name("program", bad).is_err(), "{bad:?}");
        }
        assert!(check_launch("p", &["a\0b".into()]).is_err());
        assert!(check_launch("p", &["x".repeat(MAX_SHOWN + 1)]).is_err());
        assert!(check_launch("p", &["x".repeat(MAX_SHOWN)]).is_ok());
        assert!(check_name("target", &"x".repeat(MAX_SHOWN + 1)).is_err());
    }

    #[test]
    fn launch_starts_a_program_without_a_shell() {
        // `true` ignores its arguments; shell metacharacters must not be interpreted.
        let pid = launch("true", &["; false".into(), "$(exit 1)".into()]).unwrap();
        assert!(pid > 0);
        assert!(matches!(
            launch("definitely-not-a-program-xyz", &[]),
            Err(ActionError::Refused(_))
        ));
        assert!(matches!(launch("", &[]), Err(ActionError::Refused(_))));
    }

    #[test]
    #[ignore = "starts the default handler on the real desktop; remote test machine only"]
    fn open_hands_a_target_to_the_default_handler() {
        let file = std::env::temp_dir().join(format!("hf-open-{}.txt", std::process::id()));
        std::fs::write(&file, "hello").unwrap();
        open(file.to_str().unwrap()).unwrap();
        assert!(matches!(open("-x"), Err(ActionError::Refused(_))));
        let _ = std::fs::remove_file(&file);
    }
}
