//! `Translated<V>`: one value in every language it carries, and the told answer of asking for one.
//!
//! Pattern: Value object with a told lookup. The keys are `Language` of `fs-object-language-tag` (no second tag type). A lookup never
//! falls back in silence: [`Told`] says whether the value is the exact one, a fallback (and from which language), the untagged one, or
//! missing. Input is bounded (count of tags, bytes of a text) and refused with a code, never cut.

use fs_object_language_tag::Language;

use super::{chain, english};

/// The most languages one value carries.
pub const MAX_TAGS: usize = 256;

/// The most bytes of one value, checked on every insert.
pub const TEXT_MAX_BYTES: usize = 65_536;

/// Why a value was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The value already carries [`MAX_TAGS`] languages.
    TooManyTags,
    /// The language (or the untagged slot) already has a value.
    Duplicate,
    /// A text is longer than [`TEXT_MAX_BYTES`].
    TextTooLong,
}

impl Refused {
    /// The stable code of the refusal.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TooManyTags => "translated-too-many-tags",
            Self::Duplicate => "translated-duplicate",
            Self::TextTooLong => "translated-text-too-long",
        }
    }
}

/// The answer of [`Translated::resolve`]: which value, and how it was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told<'a, V> {
    /// The value of exactly the asked language.
    Exact(&'a V),
    /// The value of a wider form of the asked language, or of English at the end of the chain: `used` says which.
    Fallback {
        /// The language whose value is shown.
        used: Language,
        /// The value.
        value: &'a V,
    },
    /// No language fits; the value that names no language is shown.
    Untagged(&'a V),
    /// Nothing fits: an empty `Translated`, or no wider form, English or untagged value.
    Missing,
}

impl<'a, V> Told<'a, V> {
    /// The value, whatever way it was found; `None` for [`Told::Missing`].
    pub fn value(&self) -> Option<&'a V> {
        match self {
            Self::Exact(value) | Self::Untagged(value) | Self::Fallback { value, .. } => {
                Some(value)
            }
            Self::Missing => None,
        }
    }

    /// True when the reader sees something other than the exact answer (a fallback, the untagged value or nothing).
    pub fn is_told_apart(&self) -> bool {
        !matches!(self, Self::Exact(_))
    }
}

/// How many bytes a value takes: the bound [`TEXT_MAX_BYTES`] is checked on every insert, so no caller can skip it.
pub trait Bounded {
    /// The size of the value in bytes.
    fn bytes(&self) -> usize;
}

impl Bounded for String {
    fn bytes(&self) -> usize {
        self.len()
    }
}

/// One value per language, plus at most one value that names no language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translated<V> {
    untagged: Option<V>,
    tagged: Vec<(Language, V)>,
}

impl<V> Default for Translated<V> {
    fn default() -> Self {
        Self {
            untagged: None,
            tagged: Vec::new(),
        }
    }
}

impl<V> Translated<V> {
    /// An empty value: every ask answers [`Told::Missing`].
    pub fn new() -> Self {
        Self::default()
    }

    /// How many languages carry a value (the untagged one is not counted).
    pub fn len(&self) -> usize {
        self.tagged.len()
    }

    /// True when neither a language nor the untagged slot carries a value.
    pub fn is_empty(&self) -> bool {
        self.tagged.is_empty() && self.untagged.is_none()
    }

    /// The languages that carry a value, in the order they were put in.
    pub fn languages(&self) -> impl Iterator<Item = &Language> {
        self.tagged.iter().map(|(language, _)| language)
    }

    /// Put the value of a language in.
    ///
    /// # Errors
    /// [`Refused::TextTooLong`] above [`TEXT_MAX_BYTES`]; [`Refused::Duplicate`] when the language has a value; [`Refused::TooManyTags`] at [`MAX_TAGS`] languages.
    pub fn insert(&mut self, language: Language, value: V) -> Result<(), Refused>
    where
        V: Bounded,
    {
        if value.bytes() > TEXT_MAX_BYTES {
            return Err(Refused::TextTooLong);
        }
        if self.tagged.iter().any(|(have, _)| *have == language) {
            return Err(Refused::Duplicate);
        }
        if self.tagged.len() >= MAX_TAGS {
            return Err(Refused::TooManyTags);
        }
        self.tagged.push((language, value));
        Ok(())
    }

    /// Put the value that names no language in.
    ///
    /// # Errors
    /// [`Refused::TextTooLong`] above [`TEXT_MAX_BYTES`]; [`Refused::Duplicate`] when there is one already.
    pub fn insert_untagged(&mut self, value: V) -> Result<(), Refused>
    where
        V: Bounded,
    {
        if value.bytes() > TEXT_MAX_BYTES {
            return Err(Refused::TextTooLong);
        }
        if self.untagged.is_some() {
            return Err(Refused::Duplicate);
        }
        self.untagged = Some(value);
        Ok(())
    }

    fn of(&self, language: &Language) -> Option<&V> {
        self.tagged
            .iter()
            .find(|(have, _)| have == language)
            .map(|(_, value)| value)
    }

    /// The value for `wanted`, and how it was found: the exact tag, then each wider form of it (`chain`), then English, then the
    /// untagged value, else missing. Never silent: the answer says which stage gave the value.
    pub fn resolve(&self, wanted: &Language) -> Told<'_, V> {
        if let Some(value) = self.of(wanted) {
            return Told::Exact(value);
        }
        for stage in chain(wanted).into_iter().chain([english()]) {
            if stage == *wanted {
                continue;
            }
            if let Some(value) = self.of(&stage) {
                return Told::Fallback { used: stage, value };
            }
        }
        match &self.untagged {
            Some(value) => Told::Untagged(value),
            None => Told::Missing,
        }
    }
}
