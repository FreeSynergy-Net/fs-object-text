#![cfg(feature = "words")]
//! Tests of `Translated`: the told lookup, the bounds, the refusals.

use fs_object_language_tag::Language;
use fs_object_text::words::{MAX_TAGS, Refused, TEXT_MAX_BYTES, Told, Translated};

fn tag(s: &str) -> Language {
    Language::parse(s).unwrap()
}

fn sample() -> Translated<String> {
    let mut t = Translated::new();
    t.insert(tag("en"), "Hello".to_owned()).unwrap();
    t.insert(tag("de"), "Hallo".to_owned()).unwrap();
    t.insert(tag("pt-BR"), "Ola".to_owned()).unwrap();
    t
}

#[test]
fn t1_the_exact_tag_is_exact() {
    let t = sample();
    assert_eq!(t.resolve(&tag("de")), Told::Exact(&"Hallo".to_owned()));
}

#[test]
fn t2_a_wider_form_is_a_told_fallback() {
    let t = sample();
    match t.resolve(&tag("de-AT")) {
        Told::Fallback { used, value } => {
            assert_eq!(used.as_str(), "de");
            assert_eq!(value.as_str(), "Hallo");
        }
        other => panic!("{other:?}"),
    }
    assert!(t.resolve(&tag("de-AT")).is_told_apart());
}

#[test]
fn t3_a_narrower_ask_does_not_find_a_wider_sibling() {
    let t = sample();
    // pt is not carried; pt-BR is narrower, so it is not offered for `pt`: English ends the chain.
    match t.resolve(&tag("pt")) {
        Told::Fallback { used, .. } => assert_eq!(used.as_str(), "en"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn t4_english_ends_the_chain_and_says_so() {
    let t = sample();
    match t.resolve(&tag("fr")) {
        Told::Fallback { used, value } => {
            assert_eq!(used.as_str(), "en");
            assert_eq!(value.as_str(), "Hello");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn t5_untagged_comes_after_every_language_and_is_told() {
    let mut t = Translated::new();
    t.insert(tag("de"), "Hallo".to_owned()).unwrap();
    t.insert_untagged("plain".to_owned()).unwrap();
    assert_eq!(t.resolve(&tag("fr")), Told::Untagged(&"plain".to_owned()));
    assert_eq!(t.resolve(&tag("de")).value().unwrap().as_str(), "Hallo");
}

#[test]
fn t6_empty_is_missing_never_a_panic() {
    let t: Translated<String> = Translated::new();
    assert!(t.is_empty());
    assert_eq!(t.resolve(&tag("de")), Told::Missing);
    assert_eq!(t.resolve(&tag("de")).value(), None);
    assert!(t.resolve(&tag("en")).is_told_apart());
}

#[test]
fn t7_a_tag_with_an_extension_falls_back_without_it() {
    let t = sample();
    match t.resolve(&tag("de-AT-u-co-phonebk")) {
        Told::Fallback { used, .. } => assert_eq!(used.as_str(), "de"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn t8_the_same_language_twice_is_refused() {
    let mut t = sample();
    assert_eq!(t.insert(tag("de"), "x".to_owned()), Err(Refused::Duplicate));
    t.insert_untagged("a".to_owned()).unwrap();
    assert_eq!(t.insert_untagged("b".to_owned()), Err(Refused::Duplicate));
    assert_eq!(t.resolve(&tag("de")).value().unwrap().as_str(), "Hallo");
}

#[test]
fn t9_the_tag_count_is_bounded() {
    let mut t = Translated::new();
    for n in 0..MAX_TAGS {
        // distinct well-formed tags: x-<n> private-use forms
        t.insert(tag(&format!("en-x-t{n}")), n.to_string()).unwrap();
    }
    assert_eq!(t.len(), MAX_TAGS);
    assert_eq!(
        t.insert(tag("de"), String::new()),
        Err(Refused::TooManyTags)
    );
}

#[test]
fn t10_a_long_text_is_refused_not_cut() {
    let mut t = Translated::new();
    let long = "a".repeat(TEXT_MAX_BYTES + 1);
    assert_eq!(t.insert(tag("en"), long.clone()), Err(Refused::TextTooLong));
    assert_eq!(t.insert_untagged(long), Err(Refused::TextTooLong));
    assert!(t.is_empty());
    t.insert(tag("en"), "a".repeat(TEXT_MAX_BYTES)).unwrap();
}

#[test]
fn t11_refusal_codes_are_stable() {
    assert_eq!(Refused::TooManyTags.code(), "translated-too-many-tags");
    assert_eq!(Refused::Duplicate.code(), "translated-duplicate");
    assert_eq!(Refused::TextTooLong.code(), "translated-text-too-long");
}
