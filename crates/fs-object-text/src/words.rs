//! The words of FreeSynergy, the part every window and every program needs (feature `words`): which language (`Language`), which text
//! (`TextId`), what is filled in (`Args`), how a sentence is asked for (`Words`) and what comes back (`Said`); the language chain, the
//! translated text, the date names and the week start of a language.
//!
//! Pattern: Strategy (callers hold a `Words`; the renderers behind it are interchangeable). Moved from the words crate of the object
//! workspace, not copied.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod args;
mod date_names;
mod language_chain;
mod language_live;
mod said;
mod text_id;
mod translated;
mod week_start;
mod interface;

pub use args::{Args, Value};
pub use date_names::{DateNames, Weekday, Width};
pub use language_chain::{chain, english, from_posix, wider};
pub use language_live::{
    Follower, LanguageChoice, LanguageOwner, LanguageWindow, RevisionNotHigher, Shown,
};
pub use said::Said;
pub use text_id::TextId;
pub use translated::{Bounded, MAX_TAGS, Refused, TEXT_MAX_BYTES, Told, Translated};
pub use week_start::{WEEK_START_CHOICES, with_week_start};
pub use interface::Words;
