#![allow(clippy::unwrap_used)]
use super::*;

fn tokens(text: &str) -> TokenStream {
    text.parse().unwrap()
}

#[test]
fn without_a_prefix_the_block_goes_through() {
    let item = tokens("impl A {}");
    assert_eq!(
        driver(tokens(""), item.clone()).to_string(),
        item.to_string()
    );
}

#[test]
fn a_prefix_defines_driver_prefix_in_front_of_the_block() {
    let out = driver(tokens("prefix = \"a11y\""), tokens("impl A {}")).to_string();
    assert!(out.contains("macro_rules ! driver_prefix"), "{out}");
    assert!(out.contains("\"a11y\""), "{out}");
    assert!(out.ends_with("impl A { }"), "{out}");
}

#[test]
fn a_bad_argument_is_a_compile_error_and_the_block_stays() {
    let out = driver(tokens("nope = 1"), tokens("impl A {}")).to_string();
    assert!(
        out.contains("compile_error") && out.ends_with("impl A { }"),
        "{out}"
    );
}
