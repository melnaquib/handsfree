use super::*;

#[test]
fn an_answer_is_returned_with_or_without_a_timeout() {
    assert_eq!(wait(|| 7, None), Some(7));
    assert_eq!(wait(|| 7, Some(Duration::from_secs(5))), Some(7));
}

#[test]
fn nobody_answering_is_none_not_an_answer() {
    let slow = || {
        thread::sleep(Duration::from_millis(300));
        MessageDialogResult::Yes
    };
    assert_eq!(wait(slow, Some(Duration::from_millis(20))), None);
}

#[test]
fn extensions_lose_their_dot_or_star_dot_and_empties() {
    assert_eq!(
        filter_extensions(&["json", ".yaml", "*.toml", " .txt ", "", "*.", "."]),
        ["json", "yaml", "toml", "txt"]
    );
    assert!(filter_extensions(&[]).is_empty());
    assert!(filter_extensions(&["", "*."]).is_empty());
}

#[test]
fn a_path_answer_and_a_timeout_on_a_file_dialog_wait() {
    let chosen = || Some(PathBuf::from("/tmp/a.json"));
    assert_eq!(
        wait(chosen, Some(Duration::from_secs(5))),
        Some(Some(PathBuf::from("/tmp/a.json")))
    );
    let slow = || {
        thread::sleep(Duration::from_millis(300));
        Some(vec![PathBuf::from("/tmp/a.json")])
    };
    assert_eq!(wait(slow, Some(Duration::from_millis(20))), None);
}

#[test]
fn the_file_dialog_functions_have_the_documented_shape() {
    type Filters<'a> = &'a [(&'a str, &'a [&'a str])];
    type Dir<'a> = Option<&'a Path>;
    type Timeout = Option<Duration>;
    let _: fn(&str, Filters, Dir, Timeout) -> Option<PathBuf> = pick_file;
    let _: fn(&str, Filters, Dir, Timeout) -> Option<Vec<PathBuf>> = pick_files;
    let _: fn(&str, &str, Filters, Dir, Timeout) -> Option<PathBuf> = save_file;
}

#[test]
fn a_dialog_with_only_empty_filters_is_still_built() {
    let _ = file_dialog("Open", &[("None", &[]), ("Blank", &["", "*."])], None);
}

#[test]
fn a_start_directory_is_applied_and_none_leaves_it_unset() {
    let with = format!(
        "{:?}",
        file_dialog("Open", &[], Some(Path::new("/tmp/recordings")))
    );
    assert!(with.contains("/tmp/recordings"), "{with}");
    let without = format!("{:?}", file_dialog("Open", &[], None));
    assert!(!without.contains("/tmp/recordings"), "{without}");
    assert_ne!(with, without);
}

#[test]
fn a_missing_start_directory_is_passed_through_unchecked() {
    let dir = Path::new("/no/such/dir/for/handsfree");
    assert!(format!("{:?}", file_dialog("Open", &[], Some(dir))).contains("/no/such/dir"));
}
