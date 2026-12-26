use model::{Holder, Media, Route};

use super::{Outputs, Refused};

fn route(text: &str) -> Route {
    text.parse().unwrap()
}

fn file(text: &str) -> Holder {
    Holder::File(text.parse().unwrap())
}

#[test]
fn an_address_is_held_by_the_first_to_take_it() {
    let mut outputs = Outputs::new();
    let mut take = |text: &str, by: &str| outputs.take(&route(text), Media::Html, file(by));
    let taken = |by: Holder| Err(Refused::Taken(by));
    let feed = || Holder::Ink(route("/feed.xml"));
    assert_eq!(take("/a/", "a.md"), Ok(()));
    assert_eq!(take("/a/", "b.md"), taken(file("a.md")));
    assert_eq!(take("/a/index.html", "b.md"), taken(file("a.md")));
    assert_eq!(take("/a/index.html.br", "b.md"), taken(file("a.md")), "a compressed copy lives there");
    assert_eq!(take("/feed.xml", "b.md"), taken(feed()));
    assert_eq!(take("/feed.xml/x/", "b.md"), taken(feed()), "a file is no folder");
    assert_eq!(take("/a", "b.md"), taken(file("a.md")), "a folder is no file");
    assert_eq!(take("/ab", "b.md"), Ok(()));
    assert_eq!(take("/a/index.html.br/x/", "b.md"), taken(file("a.md")), "a compressed copy is no folder");
    assert_eq!(take("/c.svg.gz/x/", "c.md"), Ok(()));
    assert_eq!(take("/c.svg", "c.svg"), taken(file("c.md")), "a folder is no compressed copy");
}

#[test]
fn a_name_is_as_long_as_a_file_system_takes_with_the_copies_made_of_it() {
    let mut outputs = Outputs::new();
    let mut fits = |name: usize, end: &str, media: Media| {
        outputs
            .take(&route(&format!("/{}{end}", "x".repeat(name - end.trim_end_matches('/').len()))), media, file("a"))
            .is_ok()
    };
    assert!(fits(255, "/", Media::Html) && !fits(256, "/", Media::Html));
    assert!(fits(255, ".jpg", Media::Jpeg) && !fits(256, ".jpg", Media::Jpeg));
    assert!(fits(252, ".html", Media::Html) && !fits(253, ".html", Media::Html), "room for .br and .gz");
    let deep = |parts: usize| route(&format!("/{}/", vec!["x".repeat(200); parts].join("/")));
    assert_eq!(outputs.take(&deep(10), Media::Html, file("a")), Ok(()));
    assert_eq!(outputs.take(&deep(11), Media::Html, file("a")), Err(Refused::Long(deep(11))));
}
