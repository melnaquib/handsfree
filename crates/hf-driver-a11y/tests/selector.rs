//! Linear-time behaviour of the selector parser and matcher (NFR-003).

use hf_driver_a11y::{parse_selector, MatchNode, NO_ATTRS};

#[test]
fn long_selector_parses_and_matches_wide_path() {
    let sel_text = (0..2000)
        .map(|i| format!("group[name='g{i}'] > button"))
        .collect::<Vec<_>>()
        .join(", ");
    assert!(sel_text.len() > 10_000);
    let sel = parse_selector(&sel_text).unwrap();
    assert_eq!(sel.alternatives.len(), 2000);

    let none: Vec<String> = vec![];
    let path: Vec<MatchNode> = (0..10_000)
        .map(|_| MatchNode {
            role: "group",
            name: "x",
            value: None,
            text: None,
            states: &none,
            extra: &NO_ATTRS,
            password: false,
        })
        .collect();
    let start = std::time::Instant::now();
    let mut m = sel.matcher();
    assert!(!m.accept(&path));
    assert!(start.elapsed().as_secs() < 30);
}
