//! Pattern: Value kind of the object contract – the text as a kind of object (`TextKind`), with its value type [`Text`] and its
//! refusal [`TextProblem`].
//!
//! A text is the prose of one thing (a block of a document, a description): ONE language with no declared tag, or SEVERAL languages
//! inside the same object (one entry per language tag, never one object per language). The inline markup (the `CommonMark` subset:
//! emphasis, strong, code span, link) is part of the text and is not read here: a format reads it.
//!
//! The canonical text of a value: a text of one untagged entry is the content itself; every other text is a list of sections, each
//! a header line `@@ <language tag>` followed by the content, sections sorted by tag (case-insensitive) and joined by one line break.
//! A content line that starts with `@@ ` cannot be written and is refused.
//!
//! The kind takes the strict declaration (marking `Sensitive`, sight owner, AI ceiling read with the owner's consent per record): prose is private; a container can only be stricter,
//! a wider reader comes per record through the share and the door; a change of any of the three is a change of the kind (the golden row in
//! `tests/declaration.rs`).
//!
//! The feature `words` adds the module [`words`]: the words of FreeSynergy (the language chain, `Words`, `Said`,
//! the date names, the week start). It needs the language tag crate only (the live language view is in its own crate of the languages module); without the feature the crate depends on
//! `fs-object` only.
//!
//! Not here: layers (comments, suggestions: a later card), the markup, the language names (the words crate), the media type (the
//! container's field). Without the feature the crate depends on `fs-object` only.

mod kind;
mod problem;
mod text;
#[cfg(feature = "words")]
pub mod words;

pub use kind::TextKind;
pub use problem::TextProblem;
pub use text::{MAX_BYTES, MAX_LANGUAGES, Text};
