//! `TextKind`: the kind of object "text".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_object::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Text, TextProblem};

/// The kind of object "text". Make one with `Object::<TextKind>::make(id, "The words.")`.
#[derive(Clone, Copy, Debug)]
pub struct TextKind;

impl Declared for TextKind {
    const NAME: &'static str = "text";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Sensitive;
    const SIGHT: Sight = Sight::Owner;
    // Read with the owner's consent per record (default: no consent). The contract still reports None for a masked kind until the
    // owner consent and the host's AI-read check exist; AI writes only its own marked records, never the owner's text.
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for TextKind {
    type Value = Text;
    type Problem = TextProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Text, TextProblem> {
        Text::parse(raw)
    }

    fn text(value: &Text) -> String {
        value.to_canonical()
    }
}
