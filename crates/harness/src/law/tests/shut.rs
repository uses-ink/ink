use model::{Artifacts, Media, Report};

use super::super::{Law, Shut, View};

#[test]
fn a_draft_that_is_not_shut_breaks_shut_and_so_does_a_page_that_tells_of_one() {
    let draft: model::Route = "/drafts/0123456789abcdef0123456789abcdef/".parse().unwrap();
    let held = |shut: bool, at: &model::Route, words: &str| {
        let mut files = Artifacts::within(1 << 16);
        let bytes = words.as_bytes().to_vec();
        let put =
            if shut { files.shut(at.clone(), Media::Html, bytes) } else { files.put(at.clone(), Media::Html, bytes) };
        put.unwrap();
        Shut.breaches(&View::new(&files, &Report::default())).len()
    };
    let own = draft.href().to_owned();
    assert_eq!(held(true, &draft, &own), 0);
    assert_eq!(held(false, &draft, ""), 1, "not shut");
    assert_eq!(held(false, &model::Route::home(), &own), 1, "a public page tells of it");
    assert_eq!(held(true, &draft, "/drafts/ffffffffffffffffffffffffffffffff/a.png"), 1, "of another");
}
