//! What the next report is told against, after a build that nobody heard or that came to nothing.

use model::{Answer, Order, Tells};

use crate::Place;
use crate::hand::Hand;

#[test]
fn a_look_at_a_folder_that_does_not_build_forgets_nothing_of_the_last_build() {
    let place = Place::new();
    place.write("cv.pdf", "cv");
    place.write("links.md", "[cv](cv.pdf)\n");
    let mut hand = Hand::new(&place, &[]);
    hand.live(false);
    place.write("_ink.toml", "title = \n");
    place.write("links.md", "no link\n");
    let [refused, _] = hand.build(true).unwrap();
    assert!(matches!(refused, Answer::Refused { .. }), "{refused:?}");
    place.write("_ink.toml", "title = \"wren\"\n");
    let said = hand.live(false);
    assert!(said.contains("cv.pdf was on your site until now."), "{said}");
}

#[test]
fn what_a_build_nobody_heard_took_off_the_site_is_said_to_the_next_who_listens() {
    let place = Place::new();
    place.write("cv.pdf", "cv");
    place.write("links.md", "[cv](cv.pdf)\n");
    let mut hand = Hand::new(&place, &[]);
    hand.live(false);
    place.write("links.md", "no link\n");
    let [built, _] = hand.ask(&Order { tells: Tells::Nobody, ..Hand::order(false) }).unwrap();
    assert!(matches!(built, Answer::Live { .. }), "{built:?}");
    // Nor does a look at all of it, which does not say what left.
    hand.live(true);
    drop(hand);
    let said = Hand::new(&place, &["--once"]).live(false);
    assert!(said.contains("cv.pdf was on your site until now."), "{said}");
}
