//! Whatever is done in whatever order, the folder stays in its room.

use std::num::NonZeroUsize;

use super::{Desk, ROOM, Room, path};
use crate::Draft;

#[test]
fn drafts_over_a_file_that_is_moved_on_do_not_add_up() {
    let desk = Desk::new();
    desk.send("0.md", "0123456789").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    let mut drafts = Vec::new();
    for at in 0..8 {
        let Ok(mut draft) = desk.inbox.draft(&path(&format!("{at}.md"))) else { break };
        if draft.write(0, b"0123456789").is_err() {
            break;
        }
        drafts.push(draft);
        desk.inbox.rename(&path(&format!("{at}.md")), &path(&format!("{}.md", at + 1)), false).unwrap();
    }
    let held = desk.inbox.held();
    assert!(held.bytes <= 30, "one file of 10 bytes is replaced for free in a room of 20; held {held:?}");
}

/// All is deleted, new files are begun, the deleting is undone, and the new ones are closed: once more each round.
#[test]
fn an_undo_under_open_drafts_stays_in_the_room() {
    let desk = Desk::with(Room { files: 100, ..ROOM });
    desk.send("0a.md", "0123456789").unwrap();
    desk.send("0b.md", "0123456789").unwrap();
    for round in 1..=3 {
        let _ = desk.inbox.begin();
        for name in desk.inbox.all().unwrap().into_keys() {
            desk.inbox.remove(&name).unwrap();
        }
        let drafts: Vec<Draft> = ["a", "b"]
            .into_iter()
            .filter_map(|name| {
                let mut draft = desk.inbox.draft(&path(&format!("{round}{name}.md"))).unwrap();
                draft.write(0, b"0123456789").is_ok().then_some(draft)
            })
            .collect();
        assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
        for draft in drafts {
            drop(draft.keep());
        }
        assert!(desk.held().1 <= 20, "after round {round}: {:?}", desk.held());
    }
}

/// An undo makes the file it replaces shorter and the folder fuller, so a file that is longer now has to be asked for.
#[test]
fn a_file_that_grew_is_asked_for_room_again_when_it_is_kept() {
    let desk = Desk::new();
    desk.send("a.md", "0").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    desk.send("c.md", "012345678").unwrap();
    let _ = desk.inbox.begin();
    desk.inbox.remove(&path("b.md")).unwrap();
    desk.inbox.remove(&path("c.md")).unwrap();
    desk.send("a.md", "01234").unwrap();
    let mut longer = desk.inbox.draft(&path("a.md")).unwrap();
    longer.write(0, b"0123456789").unwrap();
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    longer.keep().unwrap_err();
    assert!(desk.held().1 <= 20, "{:?}", desk.held());
}

/// Else what was cut off is taken for being sent still, and room is found that is not there.
#[test]
fn a_draft_that_is_cut_gives_back_what_was_being_sent() {
    let desk = Desk::new();
    desk.send("a.md", "0123456789").unwrap();
    desk.send("b.md", "01234").unwrap();
    let _ = desk.inbox.begin();
    desk.inbox.remove(&path("a.md")).unwrap();
    desk.inbox.remove(&path("b.md")).unwrap();
    let mut new = desk.inbox.draft(&path("y.md")).unwrap();
    new.write(0, b"0123456789").unwrap();
    let mut cut = desk.inbox.draft(&path("x.md")).unwrap();
    cut.write(0, b"0123456789").unwrap();
    cut.resize(0).unwrap();
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    new.keep().unwrap_err();
}

/// A source of choices that gives the same ones each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides.max(1) as u64).unwrap()
    }
}

#[test]
fn a_thousand_steps_in_any_order_stay_in_the_room() {
    let names = ["a", "b", "c", "d", "in/a", "in/b"];
    for seed in 1..=25_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let desk = Desk::new();
        let mut drafts: Vec<Draft> = Vec::new();
        for _ in 0..40 {
            let [name, other] = [(); 2].map(|()| path(names[dice.roll(names.len())]));
            let at = dice.roll(drafts.len());
            match dice.roll(9) {
                0 | 1 => drafts.extend(desk.inbox.draft(&name).ok()),
                2 | 3 => drop(drafts.get_mut(at).map(|draft| draft.resize(dice.roll(11) as u64))),
                4 | 5 if !drafts.is_empty() => drop(drafts.swap_remove(at).keep()),
                6 => {
                    // The same session's drafts follow, another's do not.
                    if desk.inbox.rename(&name, &other, dice.roll(2) == 0).is_ok() && dice.roll(2) == 0 {
                        for draft in &mut drafts {
                            draft.follow(&name, &other);
                        }
                    }
                }
                7 => drop(desk.inbox.prune(&name)),
                8 if dice.roll(3) == 0 => drop(desk.inbox.begin()),
                8 => drop(desk.inbox.undo(NonZeroUsize::new(1 + dice.roll(2)).unwrap())),
                _ => {}
            }
            let there = desk.inbox.count().unwrap();
            assert!(there.bytes <= 20 && there.files <= 6, "seed {seed}: {there:?}");
        }
        drafts.clear();
        desk.held();
    }
}
