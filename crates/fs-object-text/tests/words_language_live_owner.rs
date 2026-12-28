#![cfg(feature = "words")]
//! Case 3 end to end: an owner on one thread, two windows on two others, messages that carry the sender the door client
//! verified. The door itself is NOT here (its home is open); this stand-in only does what the live view asks of it: hand over
//! the verified sender with each message, in the owner's order.
//!
//! Pattern: Conformance row (one test; the transport is a channel).

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use fs_core_registry::live::{Applied, Owner, Revision, Update};
use fs_object_language_tag::Language;
use fs_object_text::words::{Follower, LanguageChoice, LanguageOwner, LanguageWindow};

/// What the door client hands to a window: the sender it verified, never one the message names itself.
struct Delivered {
    from: Owner,
    update: Update<LanguageChoice>,
}

/// The verified identity of the object host that serves the person's `me` object.
fn host() -> Owner {
    Owner::new("fs-object-host")
}

fn choice(tag: &str, week: &str) -> LanguageChoice {
    LanguageChoice::new(Language::parse(tag).unwrap(), week)
}

/// One window: a view and a follower of its texts' language, fed from its own channel; reports what it shows after each message.
fn window(
    inbox: Receiver<Delivered>,
    shown: &Sender<(String, Option<u64>)>,
    snapshot_asks: &Sender<()>,
) {
    let view = LanguageWindow::new(host(), None);
    let follower = Follower::new(|locale: &Language| locale.as_str().to_owned());
    let mut now = 0_u64;
    for message in inbox {
        now += 1;
        if view.apply(&message.from, message.update, now) == Applied::NeedSnapshot {
            snapshot_asks.send(()).unwrap();
        }
        let revision = view.shown(now).revision.map(|r| r.0);
        shown
            .send(((*follower.current(&view, now)).clone(), revision))
            .unwrap();
    }
}

#[test]
fn the_language_changes_in_two_windows_on_two_threads_without_a_restart() {
    let mut owner = LanguageOwner::new(choice("en", "auto"), Revision(1));
    let (to_a, inbox_a) = channel();
    let (to_b, inbox_b) = channel();
    let (shown_a, seen_a) = channel();
    let (shown_b, seen_b) = channel();
    let (ask, asked) = channel();
    let threads = [
        thread::spawn({
            let ask = ask.clone();
            move || window(inbox_a, &shown_a, &ask)
        }),
        thread::spawn(move || window(inbox_b, &shown_b, &ask)),
    ];
    let send = |update: Update<LanguageChoice>, from: Owner| {
        for to in [&to_a, &to_b] {
            to.send(Delivered {
                from: from.clone(),
                update: update.clone(),
            })
            .unwrap();
        }
    };
    // The windows start from the owner's snapshot; then the person chooses German with Monday first.
    send(owner.snapshot(), host());
    send(
        owner
            .change(choice("de", "mon"), Revision(7))
            .unwrap()
            .expect("a new choice"),
        host(),
    );
    // A forged message of another sender changes nothing (the windows keep German).
    let forged = Update::Snapshot {
        position: fs_core_registry::live::Position(99),
        revision: fs_core_registry::live::Revision(99),
        value: choice("fr", "sun"),
    };
    send(forged, Owner::new("somebody-else"));
    drop((to_a, to_b));
    for thread in threads {
        thread.join().unwrap();
    }
    for seen in [seen_a, seen_b] {
        let rows: Vec<_> = seen.iter().collect();
        assert_eq!(
            rows,
            vec![
                ("en".to_owned(), Some(1)),
                ("de-u-fw-mon".to_owned(), Some(7)),
                ("de-u-fw-mon".to_owned(), Some(7)),
            ]
        );
    }
    assert!(asked.try_recv().is_err(), "no window fell behind");
}
