//! The live language: the person's language choice as the `language` PART of the person's `me` object (user decision: the settings
//! of a person live in `me`, served by the object host), and a view of it in every window.
//!
//! Pattern: Observer over the registry's live view (`fs_core_registry::live`): the owner sends positioned updates, every window
//! holds a [`LanguageWindow`] (a view, never a copy), and a [`Follower`] rebuilds what a window derives from the language (its
//! `Words`, its date names) once per revision. Changing the language therefore changes the texts and the date form of every
//! open window without a restart, and a window that missed an update says so (English, with the refusal) until the owner sends a
//! snapshot, instead of showing the old language as if it were current.
//!
//! The transport, the door client and the clock are not here: the caller hands in the sender it verified and the monotonic
//! milliseconds it read, as the live view asks.

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};

use fs_core_registry::live::{
    Applied, LiveView, Owner, Position, Refusal, Revision, Update, ViewEvent,
};

use fs_object_language_tag::Language;

use super::language_chain::english;
use super::week_start::{WEEK_START_CHOICES, with_week_start};

/// What the person chose: the language and the first weekday (`auto` leaves the week to the region).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageChoice {
    locale: Language,
    week_start: String,
}

impl LanguageChoice {
    /// The choice of a language and a first weekday; a week start that is not one of [`WEEK_START_CHOICES`] is `auto`.
    pub fn new(locale: Language, week_start: &str) -> Self {
        let lower = week_start.to_ascii_lowercase();
        let week_start = if WEEK_START_CHOICES.contains(&lower.as_str()) {
            lower
        } else {
            "auto".to_owned()
        };
        Self { locale, week_start }
    }

    /// The language as chosen.
    pub fn locale(&self) -> &Language {
        &self.locale
    }

    /// The first weekday as chosen (`auto`, `mon` .. `sun`).
    pub fn week_start(&self) -> &str {
        &self.week_start
    }

    /// The language with the first weekday inside it (`de` and `sun` give `de-u-fw-sun`): what the texts and the date names are
    /// asked with.
    pub fn effective(&self) -> Language {
        with_week_start(&self.locale, &self.week_start)
    }
}

/// The owner side: the object host that serves the person's `me` object. It numbers the changes of the `language` part and makes
/// the updates the windows take. Position counts the updates of THIS part (each exactly the next); the revision is the one of
/// the `me` object at that change (it grows, but not by one per language change, because other parts change it too).
#[derive(Debug)]
pub struct LanguageOwner {
    position: Position,
    revision: Revision,
    choice: LanguageChoice,
}

/// The revision the host gave for a change is not higher than the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevisionNotHigher;

impl LanguageOwner {
    /// An owner that starts (or restarts) with `choice` at the revision of the `me` object it read it from. The position starts AT
    /// that revision, not at 1: the revision is stored with the object and only grows, and the position grows by one per change
    /// while the revision grows by at least one, so a restarted owner never sends a position or revision below what its windows
    /// already hold (a window never takes a snapshot older than it holds, so a restart at 1 would leave every open window on the
    /// old language).
    pub fn new(choice: LanguageChoice, revision: Revision) -> Self {
        Self {
            position: Position(revision.0),
            revision,
            choice,
        }
    }

    /// The whole choice now: for a window that starts, or that fell behind and asks again.
    pub fn snapshot(&self) -> Update<LanguageChoice> {
        Update::Snapshot {
            position: self.position,
            revision: self.revision,
            value: self.choice.clone(),
        }
    }

    /// The person chose again, and the `me` object is now at `revision`: the update to send to every window, or none when the
    /// choice did not change (no event for nothing; the revision is then not taken).
    ///
    /// # Errors
    /// [`RevisionNotHigher`] when the choice changed but `revision` does not grow.
    pub fn change(
        &mut self,
        choice: LanguageChoice,
        revision: Revision,
    ) -> Result<Option<Update<LanguageChoice>>, RevisionNotHigher> {
        if choice == self.choice {
            return Ok(None);
        }
        if revision <= self.revision {
            return Err(RevisionNotHigher);
        }
        self.position = self.position.next();
        self.revision = revision;
        self.choice = choice;
        Ok(Some(Update::Change {
            position: self.position,
            revision,
            value: self.choice.clone(),
        }))
    }
}

/// What a window shows now: the language, and why it is not the owner's current one when it is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The language to ask texts and dates with: the owner's, or English while the view has none to give.
    pub locale: Language,
    /// The revision of the owner's choice this was read from; none while the view refuses.
    pub revision: Option<Revision>,
    /// Why the view refuses (waiting, behind, silent, gone); none when `locale` is the owner's.
    pub refusal: Option<Refusal>,
}

/// One window's view of the language choice.
pub struct LanguageWindow {
    view: LiveView<LanguageChoice>,
}

impl LanguageWindow {
    /// A window that has heard nothing yet. `owner` is the verified identity of the object host that serves the person's `me`
    /// object; `max_silence_ms` is the bound of the host (none: never silent).
    pub fn new(owner: Owner, max_silence_ms: Option<u64>) -> Self {
        Self {
            view: LiveView::new(owner, max_silence_ms),
        }
    }

    /// Takes one message of `from` (the sender the door client verified) at `now_ms`.
    pub fn apply(&self, from: &Owner, update: Update<LanguageChoice>, now_ms: u64) -> Applied {
        self.view.apply(from, update, now_ms)
    }

    /// The owner is alive (a heartbeat, or any verified message that changes nothing): the silence clock restarts, so with a bound
    /// the window does not fall to English while the owner lives and the language did not change.
    pub fn heard(&self, from: &Owner, now_ms: u64) {
        self.view.heard(from, now_ms);
    }

    /// True while the window has no usable choice and should ask the owner for a snapshot.
    pub fn needs_snapshot(&self) -> bool {
        self.view.needs_snapshot()
    }

    /// Hears every change of the window's view from now on (read again on `Changed`).
    pub fn subscribe(&self) -> Receiver<ViewEvent> {
        self.view.subscribe()
    }

    /// The language to show at `now_ms`: the owner's, or English with the refusal named; never the old language as current.
    pub fn shown(&self, now_ms: u64) -> Shown {
        match self.view.read(now_ms) {
            Ok(seen) => Shown {
                locale: seen.value.effective(),
                revision: Some(seen.revision),
                refusal: None,
            },
            Err(refusal) => Shown {
                locale: english(),
                revision: None,
                refusal: Some(refusal),
            },
        }
    }
}

/// What the follower made last: for which revision and language, and the value.
type Made<W> = (Option<Revision>, Language, Arc<W>);

/// What a window derives from the language (its `Words`, its date names), rebuilt once per revision and shared in between.
pub struct Follower<W> {
    build: Box<dyn Fn(&Language) -> W + Send + Sync>,
    cached: Mutex<Option<Made<W>>>,
}

impl<W> Follower<W> {
    /// A follower that makes its value from the language with `build`.
    pub fn new(build: impl Fn(&Language) -> W + Send + Sync + 'static) -> Self {
        Self {
            build: Box::new(build),
            cached: Mutex::new(None),
        }
    }

    /// The value for what `window` shows at `now_ms`; made again only when the revision or the refusal state changed. The value is
    /// built outside the lock (a slow build of `Words` never blocks another window's reader); when two threads build at once,
    /// the later store wins and both get a valid value.
    pub fn current(&self, window: &LanguageWindow, now_ms: u64) -> Arc<W> {
        let shown = window.shown(now_ms);
        {
            let cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((revision, locale, value)) = cached.as_ref()
                && *revision == shown.revision
                && *locale == shown.locale
            {
                return Arc::clone(value);
            }
        }
        let value = Arc::new((self.build)(&shown.locale));
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((shown.revision, shown.locale, Arc::clone(&value)));
        value
    }
}
