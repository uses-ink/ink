use disk::Held;

use super::*;
use crate::command::check::found::Verdict;

const GIB: u64 = 1 << 30;

fn space(free: u64) -> Space {
    let (spare, each) = (GIB, 2 * GIB);
    Space { free, total: 100 * GIB, spare, each, writers: free.saturating_sub(spare) / each }
}

fn one(held: u64, room: Option<u64>, gone: bool) -> (Handle, Seen) {
    let (room, gone) = (room.map(Size), gone.then_some(ink_server::Gone::Closed));
    let writer = ink_server::Writer { room, gone, ..Default::default() };
    let held = Some(Held { files: 1, bytes: held });
    ("wren".parse().unwrap(), Seen { writer, gifts: 0, held, built: None })
}

fn verdict(here: &[(Handle, Seen)], free: u64) -> (Verdict, &'static str) {
    let space = space(free);
    let found = Found::of(space, Found::need(here, space, Size(GIB)));
    (found.verdict(), (&found).into())
}

#[test]
fn no_room_for_one_more_is_a_hint_while_nobody_is_there() {
    assert_eq!(verdict(&[], 2 * GIB), (Verdict::Hint, "tight"));
    assert_eq!(verdict(&[one(0, None, true)], 2 * GIB), (Verdict::Hint, "tight"));
    assert_eq!(verdict(&[], 4 * GIB), (Verdict::Fine, "room"));
    assert_eq!(verdict(&[], GIB - 1), (Verdict::Wrong, "short"));
}

#[test]
fn no_room_for_those_who_are_there_is_a_warning_before_anything_is_refused() {
    // One writer may fill what is left of their share, 2 GiB less the half they sent.
    let here = [one(GIB / 2, None, false)];
    assert_eq!(verdict(&here, GIB + 3 * GIB / 2 - 1), (Verdict::Odd, "promised"));
    assert_eq!(verdict(&here, GIB + 3 * GIB / 2), (Verdict::Hint, "tight"));
    // Many may still send more than one share: 4 with 1 GiB each to go.
    let many: Vec<_> = (0..4).map(|_| one(0, None, false)).collect();
    assert_eq!(verdict(&many, 5 * GIB - 1), (Verdict::Odd, "promised"));
    assert_eq!(verdict(&many, 5 * GIB), (Verdict::Fine, "room"));
    // And what the host gave one of them counts.
    assert_eq!(verdict(&[one(0, Some(8 * GIB), false)], 5 * GIB), (Verdict::Odd, "promised"));
}
