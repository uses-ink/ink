//! What a visit does with text that is pasted into it.

use crate::seat::Seat;
use crate::visit::town;

#[test]
fn what_is_pasted_into_a_list_does_nothing() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    seat.press("\x1b[200~dy\rq\x1b[201~");
    // What is typed after it is heard, and nothing was asked or done in between.
    seat.press("r").see("its new name");
    seat.press("\x15\x1b[200~pasted.md\x1b[201~\r").see("hi.md is pasted.md now");
    assert!(town.has("wren", "/pasted/"));
}
