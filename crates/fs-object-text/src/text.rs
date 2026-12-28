//! `Text`: the prose of one thing, one untagged language or several tagged ones.
//!
//! Pattern: Value object (valid on construction; the canonical text and the value are one). The parse is the ONE pure read; the check of
//! the kind calls it. `Debug` is masked: the words of a person never reach a log through it.

use std::fmt;

use crate::TextProblem;

/// The longest raw text that is looked at (1 MiB): no block of prose is near this long, and nothing may parse more.
pub const MAX_BYTES: usize = 1024 * 1024;
/// The most languages one text holds.
pub const MAX_LANGUAGES: usize = 64;
/// The longest language tag (RFC 5646 names 35 characters as the longest it needs).
const MAX_TAG: usize = 35;
/// The header marker of a section: this at the start of a line, then the tag.
const MARKER: &str = "@@ ";

#[derive(Clone, PartialEq, Eq)]
struct Entry {
    /// `None` only for the one entry of an untagged text.
    tag: Option<String>,
    content: String,
}

/// The prose of one thing: ONE entry without a language tag, or one entry per language tag (never both). Always valid.
#[derive(Clone, PartialEq, Eq)]
pub struct Text {
    entries: Vec<Entry>,
}

/// A language tag in the shape of RFC 5646 (subtags of 1 to 8 letters or digits, joined by `-`, the first of letters, 35 characters at
/// most). The shape only: whether the language exists is the words crate's question.
fn is_tag(tag: &str) -> bool {
    if tag.is_empty() || tag.len() > MAX_TAG {
        return false;
    }
    let mut parts = tag.split('-');
    let first_ok = parts
        .next()
        .is_some_and(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphabetic()));
    first_ok
        && parts.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

fn check_chars(raw: &str) -> Result<(), TextProblem> {
    if raw.len() > MAX_BYTES {
        return Err(TextProblem::TooLong);
    }
    if raw
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(TextProblem::BadCharacter);
    }
    Ok(())
}

impl Text {
    /// A text of one language with no declared tag: the content itself.
    ///
    /// # Errors
    /// `TooLong`, `BadCharacter`, `MarkerInContent` (a line starts with `@@ `, also the first).
    pub fn plain(content: &str) -> Result<Self, TextProblem> {
        check_chars(content)?;
        if content.split('\n').any(|l| l.starts_with(MARKER)) {
            return Err(TextProblem::MarkerInContent);
        }
        Ok(Self {
            entries: vec![Entry {
                tag: None,
                content: content.to_string(),
            }],
        })
    }

    /// From a raw text as typed or stored: the ONE pure parse; the check of the kind calls it. A raw text whose first line starts with
    /// `@@ ` is a list of sections, every other raw text is one untagged content. Sections are put in the order of their tags.
    ///
    /// # Errors
    /// `TooLong`, `BadCharacter`, `BadHeader` (not a language tag), `BadLanguages` (a tag twice), `TooManyLanguages`, `BadSection` (a
    /// header with no content line), `MarkerInContent` (an untagged text with a marker line).
    pub fn parse(raw: &str) -> Result<Self, TextProblem> {
        check_chars(raw)?;
        if !raw.starts_with(MARKER) {
            return Self::plain(raw);
        }
        let mut entries: Vec<Entry> = Vec::new();
        let mut lines: Vec<&str> = Vec::new();
        let mut open: Option<&str> = None;
        let mut close = |tag: Option<&str>, lines: &mut Vec<&str>| -> Result<(), TextProblem> {
            if let Some(tag) = tag {
                if lines.is_empty() {
                    return Err(TextProblem::BadSection);
                }
                entries.push(Entry {
                    tag: Some(tag.to_string()),
                    content: lines.join("\n"),
                });
                lines.clear();
            }
            Ok(())
        };
        for line in raw.split('\n') {
            if let Some(tag) = line.strip_prefix(MARKER) {
                close(open, &mut lines)?;
                if !is_tag(tag) {
                    return Err(TextProblem::BadHeader);
                }
                open = Some(tag);
            } else {
                lines.push(line);
            }
        }
        close(open, &mut lines)?;
        if entries.len() > MAX_LANGUAGES {
            return Err(TextProblem::TooManyLanguages);
        }
        entries.sort_by_key(|e| e.tag.as_deref().map(str::to_ascii_lowercase));
        let twice = entries.windows(2).any(|w| {
            w[0].tag.as_deref().map(str::to_ascii_lowercase)
                == w[1].tag.as_deref().map(str::to_ascii_lowercase)
        });
        if twice {
            return Err(TextProblem::BadLanguages);
        }
        Ok(Self { entries })
    }

    /// The canonical text: the content of an untagged text, else the sections in the order of their tags. `parse` of it is this value.
    #[must_use]
    pub fn to_canonical(&self) -> String {
        match self.entries.as_slice() {
            [Entry { tag: None, content }] => content.clone(),
            many => many
                .iter()
                .map(|e| format!("{MARKER}{}\n{}", e.tag.as_deref().unwrap_or(""), e.content))
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    /// The content of an untagged text, `None` for a text with tagged languages.
    #[must_use]
    pub fn untagged(&self) -> Option<&str> {
        match self.entries.as_slice() {
            [Entry { tag: None, content }] => Some(content),
            _ => None,
        }
    }

    /// The content of one language (the tag is compared without regard to case), `None` when the text has no such language.
    #[must_use]
    pub fn in_language(&self, tag: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|e| {
                e.tag
                    .as_deref()
                    .is_some_and(|t| t.eq_ignore_ascii_case(tag))
            })
            .map(|e| e.content.as_str())
    }

    /// The tagged languages with their content, in the order of the tags (empty for an untagged text).
    pub fn languages(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .filter_map(|e| e.tag.as_deref().map(|t| (t, e.content.as_str())))
    }
}

/// The words of a person never reach a log: only the number of languages and bytes shows.
impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes: usize = self.entries.iter().map(|e| e.content.len()).sum();
        write!(
            f,
            "Text({} entries, {bytes} bytes, masked)",
            self.entries.len()
        )
    }
}
