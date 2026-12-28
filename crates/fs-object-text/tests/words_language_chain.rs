#![cfg(feature = "words")]
//! Tests of `Language`: the BCP 47 parser, the normal form, the POSIX form and the chain.

use fs_object_language_tag::Language;
use fs_object_text::words::{chain, english, from_posix, wider};

fn tag(s: &str) -> String {
    Language::parse(s).unwrap().as_str().to_owned()
}

#[test]
fn a_tag_is_normalised() {
    assert_eq!(tag("de"), "de");
    assert_eq!(tag("DE-at"), "de-AT");
    assert_eq!(tag("zh-hans-cn"), "zh-Hans-CN");
    assert_eq!(tag("es-419"), "es-419");
    assert_eq!(tag("de-1996"), "de-1996");
    assert_eq!(tag("de-DE-u-co-phonebk"), "de-DE-u-co-phonebk");
    assert_eq!(tag("en-x-Private"), "en-x-private");
}

#[test]
fn what_is_no_tag_is_refused() {
    for bad in [
        "",
        "d",
        "de_DE",
        "de--AT",
        "de-",
        "-de",
        "1de",
        "de-Hans-Hant",
        "de-AT-DE",
        "de-A",
        "deutsch1",
        "de-Latn-x",
        "toolonglang",
        "de-\u{e4}t",
        "de AT",
    ] {
        assert!(Language::parse(bad).is_err(), "{bad:?} must be refused");
    }
}

#[test]
fn the_posix_form_loses_code_set_and_modifier_and_c_is_no_language() {
    let p = |s| from_posix(s).map(|l| l.as_str().to_owned());
    assert_eq!(p("de_DE.UTF-8@euro").as_deref(), Some("de-DE"));
    assert_eq!(p("en_US").as_deref(), Some("en-US"));
    assert_eq!(p("de").as_deref(), Some("de"));
    assert_eq!(p(" fr_CA.utf8 ").as_deref(), Some("fr-CA"));
    for none in ["", "C", "POSIX", "C.UTF-8", "  ", "_DE", "12_34"] {
        assert_eq!(p(none), None, "{none:?}");
    }
}

#[test]
fn the_chain_goes_from_the_long_tag_to_the_language() {
    let chain = |s: &str| {
        chain(&Language::parse(s).unwrap())
            .iter()
            .map(|l| l.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(chain("zh-Hans-CN"), ["zh-Hans-CN", "zh-Hans", "zh"]);
    assert_eq!(chain("de"), ["de"]);
    // an extension is cut first: no half extension is a stage
    assert_eq!(chain("de-AT-u-co-phonebk"), ["de-AT", "de"]);
    assert_eq!(chain("en-x-private"), ["en"]);
    assert_eq!(chain("de-DE-u-fw-sun"), ["de-DE", "de"]);
    assert_eq!(Language::parse("de-AT").unwrap().primary_language(), "de");
    assert_eq!(english().as_str(), "en");
}

#[test]
fn a_tag_widens_by_one_step_and_the_extension_goes_first() {
    let step = |s: &str| wider(&Language::parse(s).unwrap()).map(|l| l.as_str().to_owned());
    assert_eq!(step("zh-Hans-CN").as_deref(), Some("zh-Hans"));
    assert_eq!(step("de-AT-u-co-phonebk").as_deref(), Some("de-AT"));
    assert_eq!(step("en-x-private").as_deref(), Some("en"));
    assert_eq!(step("de"), None);
}

#[test]
fn a_tag_that_starts_with_a_singleton_has_an_empty_chain() {
    let private = Language::parse("x-private").expect("a private-use tag is well formed");
    assert!(wider(&private).is_none());
    assert_eq!(chain(&private), Vec::<Language>::new());
}
