//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head. Plus the masked `Debug` the contract promises for a sensitive kind.

use fs_object::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_text::{Text, TextKind};

fn id() -> fs_object::ObjectId {
    fs_object::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_text_kind() {
    // The kind declares Read (with the owner's consent per record); `declaration_of` of fs-object 0.9.0 still forces None for every
    // masked kind, so both are pinned until the contract stops forcing it.
    assert_eq!(TextKind::AI_CEILING, AiCeiling::Read);
    assert_eq!(
        declaration_of::<TextKind>(),
        Declaration::new(Marking::Sensitive, Sight::Owner, AiCeiling::None)
    );
    assert_eq!(TextKind::VERSION, 1);
    assert_eq!(TextKind::NAME, "text");
}

#[test]
fn the_kind_makes_an_object_from_a_good_text_and_refuses_a_bad_one() {
    assert!(Object::<TextKind>::make(id(), "The words.").is_ok());
    assert!(Object::<TextKind>::make(id(), "@@ en\nHello\n@@ de\nHallo").is_ok());
    assert!(Object::<TextKind>::make(id(), "@@ not a tag\nx").is_err());
    assert!(Object::<TextKind>::make(id(), "a\u{0}b").is_err());
}

#[test]
fn debug_never_shows_the_words() {
    let text = Text::parse("@@ en\nsecret words\n@@ de\ngeheime Worte").unwrap();
    let shown = format!("{text:?}");
    assert!(
        !shown.contains("secret") && !shown.contains("geheime"),
        "{shown}"
    );
}
