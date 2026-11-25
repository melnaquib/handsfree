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
