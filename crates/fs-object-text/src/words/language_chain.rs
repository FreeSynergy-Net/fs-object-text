//! The language tag of the texts: English as the last stage, the chain from the long tag to the language, and the tag out of the
//! environment (`LANG`). The tag itself is `Language` of `fs-object-language-tag`: the ONE BCP 47 parse.
//!
//! Pattern: none (plain functions over the value `Language`).

use fs_object_language_tag::Language;

/// English, the last stage of every chain.
///
/// # Panics
/// Never: `en` is a well-formed tag.
#[must_use]
pub fn english() -> Language {
    Language::parse("en").expect("`en` is a well-formed language tag")
}

/// The next wider form of a tag, the ONE place of the widening rule (RFC 4647 section 3.4, Lookup): an extension (`-u-`, `-t-`, `-x-` and
/// every other singleton with what follows) is not part of the language and goes first, as one step; otherwise the last subtag goes.
/// `None` for a bare language (`de`) and for a form that is no tag. A tag that STARTS with a singleton (`x-private`) has no language part to keep:
/// its extension goes first and nothing is left, so its chain is empty.
#[must_use]
pub fn wider(language: &Language) -> Option<Language> {
    let tag = language.as_str();
    let base: Vec<&str> = tag.split('-').take_while(|part| part.len() != 1).collect();
    if base.len() != tag.split('-').count() {
        return Language::parse(&base.join("-")).ok();
    }
    let (head, _) = tag.rsplit_once('-')?;
    Language::parse(head).ok()
}

/// The tag and its shorter forms, longest first: `zh-Hans-CN`, `zh-Hans`, `zh`. The extensions are not part of a language: a tag with an
/// extension starts at the form without it (`de-AT-u-co-phonebk` gives `de-AT`, `de`). English is not added; the caller ends every chain
/// with it. It is made of [`wider`].
#[must_use]
pub fn chain(language: &Language) -> Vec<Language> {
    let first = if language.as_str().split('-').any(|part| part.len() == 1) {
        wider(language)
    } else {
        Some(language.clone())
    };
    std::iter::successors(first, wider).collect()
}

/// From the value of `LANG`, `LC_ALL` and the like (`de_DE.UTF-8@euro`): the code set and modifier are dropped, `_` becomes `-`.
/// `None` for an empty value, `C`, `POSIX` (no language) or anything that is no tag.
#[must_use]
pub fn from_posix(value: &str) -> Option<Language> {
    let value = value.trim();
    let base = value.split(['.', '@']).next().unwrap_or_default();
    if base.is_empty() || base == "C" || base == "POSIX" {
        return None;
    }
    Language::parse(&base.replace('_', "-")).ok()
}
