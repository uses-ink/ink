use super::{Desk, path, why};
use crate::Draft;

/// A draft over a file, ten bytes long; refused when there is no room for it.
fn over(desk: &Desk, name: &str) -> exn::Result<Draft, crate::Error> {
    let mut draft = desk.inbox.draft(&path(name))?;
    draft.write(0, b"0123456789")?;
    Ok(draft)
}

/// The room is 6 files and 20 bytes.
#[test]
fn open_drafts_over_one_file_stay_near_the_room() {
    let desk = Desk::new();
    desk.send("a.md", "0123456789").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    let drafts: Vec<_> = (0..64).filter_map(|_| over(&desk, "a.md").ok()).collect();
    let held = desk.inbox.held();
    drop(drafts);
    assert!(held.bytes <= 30 && held.files <= 7, "room 6 files, 20 bytes; held {held:?}");
}

#[test]
fn a_file_moved_away_under_a_draft_does_not_grow_the_folder_past_its_room() {
    let desk = Desk::new();
    desk.send("a.md", "0123456789").unwrap();
    for at in 0..20 {
        // Refused from the second round on, at one step or another.
        if let Ok(draft) = over(&desk, "a.md") {
            // Another session of the same writer, which does not know the draft.
            desk.inbox.rename(&path("a.md"), &path(&format!("{at}.md")), false).unwrap();
            drop(draft.keep());
        }
        drop(desk.send("a.md", "0123456789"));
    }
    let (files, bytes) = desk.held();
    assert!(bytes <= 20 && files <= 6, "room 6 files, 20 bytes; the folder holds {files} files, {bytes} bytes");
}

/// One session renames what it writes, and another takes that away before it is closed.
#[test]
fn a_draft_that_followed_its_file_is_asked_for_room_when_that_file_is_gone() {
    let desk = Desk::new();
    desk.send("a.md", "0123456789").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    let (from, to) = (path("a.md"), path("c.md"));
    for at in 0..20 {
        // Refused from the second round on, at one step or another.
        if let Ok(mut draft) = over(&desk, "a.md") {
            desk.inbox.rename(&from, &to, false).unwrap();
            draft.follow(&from, &to);
            desk.inbox.rename(&to, &path(&format!("{at}.md")), false).unwrap();
            drop(draft.keep());
        }
        drop(desk.send("a.md", "0123456789"));
    }
    let (files, bytes) = desk.held();
    assert!(bytes <= 20 && files <= 6, "room 6 files, 20 bytes; the folder holds {files} files, {bytes} bytes");
}

/// 17 of 20 are held, and a file of 4 is sent again, longer.
#[test]
fn a_file_that_grows_fits_when_the_folder_does_without_the_old_one() {
    let desk = Desk::new();
    desk.send("a.md", "0123").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    desk.send("c.md", "012").unwrap();
    assert!(matches!(*desk.send("a.md", "01234567").unwrap_err(), crate::Error::Full { .. }));
    desk.send("a.md", "0123456").unwrap();
    assert_eq!(desk.held(), (3, 20));
}

#[test]
fn a_file_sent_again_while_the_first_hangs_is_refused_for_that_and_not_as_a_full_folder() {
    let desk = Desk::new();
    desk.send("a.md", "0123456789").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    let mut hangs = desk.inbox.draft(&path("a.md")).unwrap();
    hangs.write(0, b"01234").unwrap();
    assert!(matches!(*desk.send("a.md", "abcdefghij").unwrap_err(), crate::Error::Twice { .. }));
    // A new file is refused as what it is.
    assert!(matches!(*desk.send("c.md", "x").unwrap_err(), crate::Error::Full { .. }));
    drop(hangs);
    desk.send("a.md", "abcdefghij").unwrap();
}

#[test]
fn a_second_upload_of_a_file_is_blamed_only_while_that_is_why() {
    let desk = Desk::new();
    desk.send("a.md", "01234").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    desk.send("c.md", "01234").unwrap();
    let hangs = desk.inbox.draft(&path("a.md")).unwrap();
    let mut second = desk.inbox.draft(&path("a.md")).unwrap();
    assert!(matches!(why(second.write(0, b"01234")), crate::Error::Twice { .. }));
    // Alone it would not fit either.
    assert!(matches!(why(second.write(0, b"0123456789")), crate::Error::Full { .. }));
    // The other has ended, and the folder is as full.
    drop(hangs);
    assert!(matches!(why(second.write(0, b"01234")), crate::Error::Full { .. }));
}

#[test]
fn a_draft_whose_folder_is_moved_deep_makes_none_too_deep() {
    let desk = Desk::with(super::Room { files: 99, ..super::ROOM });
    let deep = vec!["d"; super::Inbox::DEEPEST - 1].join("/");
    desk.inbox.folders(&path(&deep)).unwrap();
    desk.inbox.folder(&path("in")).unwrap();
    let mut draft = desk.inbox.draft(&path("in/x/y/z/a.md")).unwrap();
    let to = path(&format!("{deep}/in"));
    desk.inbox.rename(&path("in"), &to, false).unwrap();
    draft.follow(&path("in"), &to);
    let refused = super::why(draft.keep());
    assert!(matches!(refused, crate::Error::Deep { .. }), "{refused:?}");
}
