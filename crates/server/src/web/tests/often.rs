//! A site that changes while it is read, once or all the time.

use std::num::NonZeroU32;

use super::{Place, body};

#[test]
fn a_site_replaced_while_it_is_read_is_read_again() {
    let place = Place::new();
    assert_eq!(body(place.ask("wren.uses.ink", "/", &[])), b"<p>one</p>");
    place.publish("two");
    assert_eq!(body(place.ask("wren.uses.ink", "/", &[])), b"<p>two</p>");
}

/// Else whoever asks again and again has the server read a long list as often as a build that was taken over changes it.
#[test]
fn a_site_that_changes_more_often_than_it_may_be_built_is_not_read_each_time() {
    let place = Place::built(NonZeroU32::MIN);
    let there = || body(place.ask("wren.uses.ink", "/", &[]));
    assert_eq!(there(), b"<p>one</p>");
    place.publish("two");
    assert_eq!(there(), b"<p>two</p>");
    for text in ["three", "four"] {
        place.publish(text);
        assert_eq!(there(), b"<p>two</p>", "it is read again when a build could have changed it");
    }
    std::fs::remove_file(place.layout.site(&"wren".parse().unwrap()).join("pack")).unwrap();
    assert_ne!(there(), b"<p>two</p>", "one that is gone is gone at once");
}
