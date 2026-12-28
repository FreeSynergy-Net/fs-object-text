#![cfg(feature = "words")]
//! Pattern: none (test). The level row: the words sit INSIDE the text kind crate, so the crate never depends on a format crate that
//! reads texts (`fs-format-mf2`): the format sits ABOVE the words, never below them.

use std::fs;
use std::path::Path;

#[test]
fn the_text_crate_does_not_depend_on_a_format_crate() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    for line in manifest.lines() {
        let key = line.split('=').next().unwrap_or_default().trim();
        assert!(
            !key.starts_with("fs-format-"),
            "the text crate must not depend on {key}"
        );
    }
}
