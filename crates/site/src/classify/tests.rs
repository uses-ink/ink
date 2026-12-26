use model::{Code, Media, Path, Problem};

use super::{Class, Named, Special};

fn path(name: &str) -> Path {
    name.parse().unwrap()
}

fn class(name: &str) -> Class {
    Class::of(&path(name)).unwrap()
}

fn named(name: &str) -> Named {
    match class(name) {
        Class::Writing(named) => named,
        other => panic!("{name} is {other:?}"),
    }
}

#[test]
fn a_dated_name_becomes_a_post_named_after_the_rest() {
    let post = named("2026-12-18-gear-ratios.md");
    assert_eq!((post.slug.as_str(), post.odd), ("gear-ratios", None));
    assert_eq!(post.date.unwrap().to_string(), "2026-12-18");
    assert_eq!(named("2026-12-18.md").slug.as_str(), "2026-12-18", "a date alone names the post");
}

#[test]
fn an_undated_name_becomes_a_page() {
    for (name, slug) in [("notes/About Me.md", "about-me"), ("2026-12-18th.md", "2026-12-18th"), ("é.md", "é")] {
        assert_eq!(named(name), Named { slug: slug.parse().unwrap(), date: None, odd: None });
    }
}

#[test]
fn a_date_that_is_not_one_is_a_page_with_a_note() {
    let page = named("2026-13-45-oops.md");
    assert_eq!((page.date, page.slug.as_str()), (None, "2026-13-45-oops"));
    assert_eq!(page.odd.as_ref().map(Code::from), Some(Code::NameDate));
    assert_eq!(named("2026-1-5-a.md").odd, Some(Problem::NameDate { text: "2026-1-5".to_owned() }));
    assert_eq!(named("2026-1-5.md").odd, Some(Problem::NameDate { text: "2026-1-5".to_owned() }));
    assert_eq!(named("2026-1-ideas.md").odd, None);
}

#[test]
fn ink_files_are_recognised_where_they_belong() {
    assert_eq!(class("_readme.md"), Class::Special(Special::Readme));
    assert_eq!(class("notes/README.md"), Class::Special(Special::Readme));
    assert_eq!(class("_footer.md"), Class::Special(Special::Footer));
    assert_eq!(class("_styles.css"), Class::Special(Special::Style));
    assert_eq!(class("notes/_ink.toml"), Class::Special(Special::Settings));
    assert_eq!(class("pics/canal.JPG"), Class::Picture(Media::Jpeg));
}

#[test]
fn of_several_names_the_preferred_one_ranks_first() {
    let mut names = ["index.md", "readme.md", "_index.md", "_README.md", "README.md", "_readme.md"].map(path);
    names.sort_by_key(|name| (Special::Readme.rank(name), name.clone()));
    assert_eq!(
        names.map(|name| name.to_string()),
        ["_readme.md", "_README.md", "README.md", "readme.md", "_index.md", "index.md"]
    );
}

#[test]
fn an_underscore_keeps_any_file_off_the_site() {
    for name in ["_draft.jpg", "_later.md", "notes/_footer.md", "_drafts/README.md", "a/_b/c.png"] {
        assert_eq!(class(name), Class::Private, "{name}");
    }
}

#[test]
fn files_ink_has_no_use_for_are_refused_with_a_code() {
    let refused = |name: &str| Code::from(&Class::of(&path(name)).unwrap_err());
    assert_eq!(refused("deck.docx"), Code::FileKind);
    assert_eq!(refused("!!.md"), Code::NameEmpty);
}

#[test]
fn a_picture_named_dark_stands_in_for_the_one_beside_it() {
    let light = |name: &str| Class::light(&path(name)).map(|path| path.to_string());
    assert_eq!(light("pics/boat.dark.png").as_deref(), Some("pics/boat.png"));
    assert_eq!(light("boat.dark.SVG").as_deref(), Some("boat.SVG"));
    for name in ["boat.png", "dark.png", "boat-dark.png", ".dark.png"] {
        assert_eq!(light(name), None, "{name}");
    }
}
