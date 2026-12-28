//! The pure parse: one language, several, the canonical form, the limits and hostile input.

use fs_object_text::{MAX_BYTES, MAX_LANGUAGES, Text, TextProblem};

#[test]
fn a_plain_text_is_one_untagged_content_and_its_own_canonical_form() {
    let t = Text::parse("Hello *world*.\nSecond line.").unwrap();
    assert_eq!(t.untagged(), Some("Hello *world*.\nSecond line."));
    assert_eq!(t.to_canonical(), "Hello *world*.\nSecond line.");
    assert_eq!(t.languages().count(), 0);
}

#[test]
fn an_empty_text_is_an_empty_untagged_content() {
    assert_eq!(Text::parse("").unwrap().untagged(), Some(""));
}

#[test]
fn several_languages_live_in_one_text_and_come_in_the_order_of_their_tags() {
    let t = Text::parse("@@ fr\nSalut\n@@ de\nHallo\n@@ en-GB\nHello").unwrap();
    let got: Vec<_> = t.languages().collect();
    assert_eq!(got, [("de", "Hallo"), ("en-gb", "Hello"), ("fr", "Salut")]);
    assert_eq!(t.in_language("EN-gb"), Some("Hello"));
    assert_eq!(t.in_language("it"), None);
    assert_eq!(t.untagged(), None);
}

#[test]
fn the_canonical_form_gives_the_same_value_back() {
    for raw in [
        "plain",
        "",
        "@@ en\nHello",
        "@@ en\nHello\n@@ de\nHallo",
        "@@ en\n\n@@ de\nx",
        "@@ en\nlines\n\nwith a blank end\n\n@@ de\nHallo\n",
        "@@ de\n\n",
    ] {
        let t = Text::parse(raw).unwrap();
        assert_eq!(Text::parse(&t.to_canonical()).unwrap(), t, "{raw:?}");
    }
    let unsorted = Text::parse("@@ fr\nb\n@@ de\na").unwrap();
    assert_eq!(unsorted.to_canonical(), "@@ de\na\n@@ fr\nb");
}

#[test]
fn a_tag_is_one_value_in_every_case() {
    let upper = Text::parse("@@ EN\nHello\n@@ De-ch\nGruezi").unwrap();
    let lower = Text::parse("@@ en\nHello\n@@ de-CH\nGruezi").unwrap();
    assert_eq!(upper, lower);
    assert_eq!(upper.to_canonical(), "@@ de-ch\nGruezi\n@@ en\nHello");
}

#[test]
fn a_content_with_a_trailing_line_break_keeps_it() {
    let t = Text::parse("@@ en\nHello\n\n@@ de\nHallo").unwrap();
    assert_eq!(t.in_language("en"), Some("Hello\n"));
}

#[test]
fn bad_headers_and_repeated_languages_are_refused() {
    assert_eq!(Text::parse("@@ \nx"), Err(TextProblem::BadHeader));
    assert_eq!(Text::parse("@@ en us\nx"), Err(TextProblem::BadHeader));
    assert_eq!(Text::parse("@@ 12\nx"), Err(TextProblem::BadHeader));
    assert_eq!(Text::parse("@@ en-\nx"), Err(TextProblem::BadHeader));
    assert_eq!(Text::parse("@@ abcdefghi\nx"), Err(TextProblem::BadHeader));
    assert_eq!(
        Text::parse("@@ en\na\n@@ EN\nb"),
        Err(TextProblem::BadLanguages)
    );
    assert_eq!(Text::parse("@@ en\n@@ de\nx"), Err(TextProblem::BadSection));
}

#[test]
fn a_marker_line_in_an_untagged_text_cannot_be_written() {
    assert_eq!(
        Text::parse("first\n@@ en\nx"),
        Err(TextProblem::MarkerInContent)
    );
    assert_eq!(Text::plain("@@ en"), Err(TextProblem::MarkerInContent));
    assert!(Text::plain("a @@ b").is_ok());
}

#[test]
fn control_characters_and_carriage_returns_are_refused_a_tab_is_not() {
    assert_eq!(Text::parse("a\rb"), Err(TextProblem::BadCharacter));
    assert_eq!(Text::parse("a\u{0}b"), Err(TextProblem::BadCharacter));
    assert_eq!(Text::parse("a\u{7f}b"), Err(TextProblem::BadCharacter));
    assert!(Text::parse("a\tb").is_ok());
}

#[test]
fn the_limits_hold_at_exactly_the_edge() {
    assert!(Text::parse(&"a".repeat(MAX_BYTES)).is_ok());
    assert_eq!(
        Text::parse(&"a".repeat(MAX_BYTES + 1)),
        Err(TextProblem::TooLong)
    );
    let many = |n: usize| {
        (0..n)
            .map(|i| format!("@@ x-{i}\nt"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(Text::parse(&many(MAX_LANGUAGES)).is_ok());
    assert_eq!(
        Text::parse(&many(MAX_LANGUAGES + 1)),
        Err(TextProblem::TooManyLanguages)
    );
}
