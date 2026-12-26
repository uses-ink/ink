use std::io::Write as _;

use crate::place::Place;
use crate::soon::soon;

#[test]
fn a_host_that_answers_no_search_has_no_page_lead_to_it() {
    let place = Place::new();
    let leads = || place.page().contains("href=\"/search/\"");
    let running = place.start();
    let mut sent = place.send(&running, "hi.md");
    sent.stdin.take().unwrap().write_all(b"# Hi\n\n[look for more](/search/)\n").unwrap();
    assert!(sent.wait().unwrap().success() && leads());
    drop(running);
    for (words, there) in [(&["--search.share", "0"][..], false), (&[], true)] {
        let _running = place.told(words);
        soon("the site is as it was", || leads() == there);
    }
}
