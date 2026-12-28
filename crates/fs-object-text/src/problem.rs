//! `TextProblem`: why typed text is no text of this kind.
//!
//! Pattern: Value object – a plain code, no sentence (texts are text objects). No `Deserialize`: it is not a stored form.

/// Why typed text is no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextProblem {
    /// Longer than [`crate::MAX_BYTES`].
    TooLong,
    /// A control character other than the line break and the tab (a carriage return too: one line-break form).
    BadCharacter,
    /// A section header that is no language tag, or a section without its header line.
    BadHeader,
    /// The same language tag twice (case-insensitive), or an untagged entry beside a tagged one.
    BadLanguages,
    /// More than [`crate::MAX_LANGUAGES`] sections.
    TooManyLanguages,
    /// A section with no content line at all (`@@ en` straight followed by the next header).
    BadSection,
    /// A content line of an untagged text starts with the header marker `@@ `.
    MarkerInContent,
}

impl TextProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::TooLong => "TooLong",
            Self::BadCharacter => "BadCharacter",
            Self::BadHeader => "BadHeader",
            Self::BadLanguages => "BadLanguages",
            Self::TooManyLanguages => "TooManyLanguages",
            Self::BadSection => "BadSection",
            Self::MarkerInContent => "MarkerInContent",
        }
    }
}

impl std::fmt::Display for TextProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for TextProblem {}
