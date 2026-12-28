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
    const AI_CEILING: AiCeiling = AiCeiling::None;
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
