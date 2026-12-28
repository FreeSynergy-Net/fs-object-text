#![cfg(feature = "words")]
//! The live language: rows with two windows reading the one owner's choice.
//!
//! Pattern: Conformance rows (one test per rule).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_core_registry::live::{Applied, Owner, Refusal, Revision, Update, ViewEventKind};
use fs_object_language_tag::Language;
use fs_object_text::words::{Follower, LanguageChoice, LanguageOwner, LanguageWindow, english};

fn choice(tag: &str, week: &str) -> LanguageChoice {
    LanguageChoice::new(Language::parse(tag).unwrap(), week)
}

/// The verified identity of the object host that serves the person's `me` object.
fn me() -> Owner {
    Owner::new("fs-object-host")
}

fn owner_at(tag: &str) -> LanguageOwner {
    LanguageOwner::new(choice(tag, "auto"), Revision(1))
}

/// A window that heard the owner's snapshot.
fn started(owner: &LanguageOwner) -> LanguageWindow {
    let window = LanguageWindow::new(me(), None);
    assert_eq!(window.apply(&me(), owner.snapshot(), 0), Applied::Accepted);
    window
}

/// LL-1: a window that heard nothing shows English and says why (it never invents a language), and asks for a snapshot.
#[test]
fn ll1_before_the_first_message_a_window_shows_english_and_names_the_refusal() {
    let window = LanguageWindow::new(me(), None);
    let shown = window.shown(0);
    assert_eq!(shown.locale, english());
    assert_eq!(shown.refusal, Some(Refusal::NotYetSeen));
    assert_eq!(shown.revision, None);
    assert!(window.needs_snapshot());
}

/// LL-2 (case 3): the language changes once, and BOTH windows show the new language, with the first weekday inside it.
#[test]
fn ll2_one_change_reaches_two_windows_without_a_restart() {
    let mut owner = owner_at("en");
    let (a, b) = (started(&owner), started(&owner));
    let (heard_a, heard_b) = (a.subscribe(), b.subscribe());
    assert_eq!(a.shown(1).locale.as_str(), "en");
    let update = owner
        .change(choice("de", "mon"), Revision(2))
        .unwrap()
        .expect("a new choice");
    assert_eq!(a.apply(&me(), update.clone(), 2), Applied::Accepted);
    assert_eq!(b.apply(&me(), update, 2), Applied::Accepted);
    for window in [&a, &b] {
        let shown = window.shown(3);
        assert_eq!(shown.locale.as_str(), "de-u-fw-mon");
        assert_eq!(shown.revision, Some(Revision(2)));
        assert_eq!(shown.refusal, None);
    }
    for heard in [&heard_a, &heard_b] {
        assert_eq!(heard.try_recv().unwrap().kind, ViewEventKind::Changed);
        assert!(heard.try_recv().is_err(), "exactly one event per change");
    }
}

/// LL-3: the same choice again is no change: no update, no event.
#[test]
fn ll3_the_same_choice_is_no_change() {
    let mut owner = owner_at("de");
    let window = started(&owner);
    let heard = window.subscribe();
    assert!(
        owner
            .change(choice("de", "auto"), Revision(2))
            .unwrap()
            .is_none()
    );
    assert!(heard.try_recv().is_err());
    // A week start that is no choice is `auto`, so it is also the same choice.
    assert!(
        owner
            .change(choice("de", "someday"), Revision(3))
            .unwrap()
            .is_none()
    );
}

/// LL-4: a window that missed one update is behind: it shows English and the refusal, never the old language as current; the
/// other window is not affected; a snapshot heals it.
#[test]
fn ll4_a_window_that_missed_an_update_is_behind_until_a_snapshot() {
    let mut owner = owner_at("en");
    let (a, b) = (started(&owner), started(&owner));
    let missed = owner
        .change(choice("de", "auto"), Revision(2))
        .unwrap()
        .unwrap();
    let next = owner
        .change(choice("fr", "auto"), Revision(3))
        .unwrap()
        .unwrap();
    assert_eq!(b.apply(&me(), missed, 1), Applied::Accepted);
    assert_eq!(b.apply(&me(), next.clone(), 2), Applied::Accepted);
    assert_eq!(a.apply(&me(), next, 2), Applied::NeedSnapshot);
    let shown = a.shown(3);
    assert_eq!(shown.locale, english());
    assert!(matches!(shown.refusal, Some(Refusal::Behind(_))));
    assert!(a.needs_snapshot());
    assert_eq!(b.shown(3).locale.as_str(), "fr");
    assert_eq!(a.apply(&me(), owner.snapshot(), 4), Applied::Accepted);
    assert_eq!(a.shown(5).locale.as_str(), "fr");
}

/// LL-5: only the owner's verified identity changes a window.
#[test]
fn ll5_a_message_of_another_sender_changes_nothing() {
    let mut owner = owner_at("en");
    let window = started(&owner);
    let update = owner
        .change(choice("de", "auto"), Revision(2))
        .unwrap()
        .unwrap();
    assert_eq!(
        window.apply(&Owner::new("somebody-else"), update, 1),
        Applied::NotOwner
    );
    assert_eq!(window.shown(2).locale.as_str(), "en");
}

/// LL-6: what a window derives from the language is made once per revision and shared; after a change it is made again, in
/// each window, from that window's own view.
#[test]
fn ll6_the_derived_value_is_made_once_per_revision_in_each_window() {
    let built = Arc::new(AtomicUsize::new(0));
    let make = |built: Arc<AtomicUsize>| {
        Follower::new(move |locale: &Language| {
            built.fetch_add(1, Ordering::SeqCst);
            locale.as_str().to_owned()
        })
    };
    let mut owner = owner_at("en");
    let (a, b) = (started(&owner), started(&owner));
    let (follow_a, follow_b) = (make(Arc::clone(&built)), make(Arc::clone(&built)));
    let first = follow_a.current(&a, 0);
    assert_eq!(*first, "en");
    assert!(
        Arc::ptr_eq(&first, &follow_a.current(&a, 1)),
        "shared, not rebuilt"
    );
    assert_eq!(built.load(Ordering::SeqCst), 1);
    let update = owner
        .change(choice("de", "auto"), Revision(2))
        .unwrap()
        .unwrap();
    a.apply(&me(), update.clone(), 2);
    b.apply(&me(), update, 2);
    assert_eq!(*follow_a.current(&a, 3), "de");
    assert_eq!(*follow_b.current(&b, 3), "de");
    assert_eq!(built.load(Ordering::SeqCst), 3, "a: en, de; b: de");
    assert_eq!(*follow_a.current(&a, 4), "de");
    assert_eq!(built.load(Ordering::SeqCst), 3);
}

/// LL-7: the owner's sequence: positions and revisions grow by one per real change.
#[test]
fn ll7_the_owner_numbers_its_changes() {
    let mut owner = owner_at("en");
    let first = owner
        .change(choice("de", "auto"), Revision(2))
        .unwrap()
        .unwrap();
    let second = owner
        .change(choice("fr", "auto"), Revision(3))
        .unwrap()
        .unwrap();
    let (
        fs_core_registry::live::Update::Change {
            position: p1,
            revision: r1,
            ..
        },
        fs_core_registry::live::Update::Change {
            position: p2,
            revision: r2,
            ..
        },
    ) = (first, second)
    else {
        panic!("changes");
    };
    assert_eq!((p1.0, r1.0, p2.0, r2.0), (2, 2, 3, 3));
}

/// LL-8: the revision is the one of the `me` object, so it may jump (other parts of `me` changed in between) while the position
/// of the part grows by one; a window takes it. A revision that does not grow is refused by the owner, and nothing is sent.
#[test]
fn ll8_the_revision_is_the_one_of_the_me_object() {
    let mut owner = owner_at("en");
    let window = started(&owner);
    let update = owner
        .change(choice("de", "auto"), Revision(40))
        .unwrap()
        .unwrap();
    assert!(matches!(
        &update,
        Update::Change {
            revision: Revision(40),
            ..
        }
    ));
    assert_eq!(window.apply(&me(), update, 1), Applied::Accepted);
    assert_eq!(window.shown(2).revision, Some(Revision(40)));
    assert_eq!(
        owner.change(choice("fr", "auto"), Revision(40)),
        Err(fs_object_text::words::RevisionNotHigher)
    );
    assert_eq!(window.shown(3).locale.as_str(), "de");
}

/// LL-9: an owner that restarts (new owner from the stored choice and the stored revision of `me`) is taken by the windows that
/// are open: its snapshot is not older than what they hold, and its next change is the next position.
#[test]
fn ll9_a_restarted_owner_is_taken_by_the_open_windows() {
    let mut owner = owner_at("en");
    let window = started(&owner);
    let mut last = Revision(1);
    for (i, tag) in ["de", "fr", "it"].iter().enumerate() {
        last = Revision(10 + i as u64 * 5);
        let update = owner.change(choice(tag, "auto"), last).unwrap().unwrap();
        assert_eq!(window.apply(&me(), update, 1), Applied::Accepted);
    }
    assert_eq!(window.shown(2).locale.as_str(), "it");
    // The host restarts: it reads the stored choice and the stored revision of `me`, and starts a new owner.
    let mut again = LanguageOwner::new(choice("es", "auto"), last);
    assert_eq!(window.apply(&me(), again.snapshot(), 3), Applied::Accepted);
    assert_eq!(window.shown(4).locale.as_str(), "es");
    let next = again
        .change(choice("pt", "auto"), Revision(last.0 + 1))
        .unwrap()
        .unwrap();
    assert_eq!(window.apply(&me(), next, 5), Applied::Accepted);
    assert_eq!(window.shown(6).locale.as_str(), "pt");
}

/// LL-10: with a silence bound, a heartbeat of the owner keeps the window on its language; without it the window falls to English.
#[test]
fn ll10_a_heartbeat_keeps_a_bounded_window_on_its_language() {
    let owner = owner_at("de");
    let (alive, silent) = (
        LanguageWindow::new(me(), Some(1_000)),
        LanguageWindow::new(me(), Some(1_000)),
    );
    for window in [&alive, &silent] {
        assert_eq!(window.apply(&me(), owner.snapshot(), 0), Applied::Accepted);
    }
    alive.heard(&me(), 900);
    alive.heard(&Owner::new("somebody-else"), 1_900);
    assert_eq!(alive.shown(1_800).locale.as_str(), "de");
    assert_eq!(silent.shown(1_800).locale, english());
    assert_eq!(silent.shown(1_800).refusal, Some(Refusal::Silent));
    // A heartbeat of another sender restarts nothing.
    assert_eq!(alive.shown(2_000).refusal, Some(Refusal::Silent));
}
