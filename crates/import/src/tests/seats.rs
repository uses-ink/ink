use std::collections::BTreeSet;

use super::{carried, texts};

#[test]
fn two_posts_with_one_name_and_two_addresses_both_come() {
    let post = |day: &str| format!("---\ndate: {day}\nslug: same\n---\n{day}\n");
    let days = ["2020-01-02", "2021-01-02", "2022-01-02"].map(post);
    let files = [
        ("hugo.toml", "[permalinks]\nposts = '/:year/:slug/'\n"),
        ("content/posts/a.md", &*days[0]),
        ("content/posts/b.md", &*days[1]),
        ("content/posts/c.md", &*days[2]),
    ];
    let (_, all) = carried(&files);
    let texts = texts(&all);
    assert_eq!(
        texts.keys().copied().skip(1).collect::<Vec<_>>(),
        ["posts/same-2.md", "posts/same-3.md", "posts/same.md"]
    );
    assert!(texts["posts/same-2.md"].contains("- /2021/same"), "{}", texts["posts/same-2.md"]);
    assert_eq!((all.renamed.len(), all.lost.len(), all.without.len()), (2, 0, 0));
    // With one address there, one of them was never seen.
    let (_, all) = carried(&[("hugo.toml", ""), files[1], files[2]]);
    let names = |paths: &[model::Path]| paths.iter().map(ToString::to_string).collect::<BTreeSet<_>>();
    assert_eq!(
        (names(&all.lost), names(&all.without)),
        (names(&all.without), ["content/posts/b.md".to_owned()].into())
    );
}

#[test]
fn two_posts_of_two_days_have_no_address_in_common() {
    let (_, carried) = carried(&[
        ("_config.yml", ""),
        ("_posts/2020-01-02-same.md", "---\n---\none\n"),
        ("_posts/2021-01-02-same.md", "---\n---\ntwo\n"),
    ]);
    let texts = texts(&carried);
    assert_eq!(texts.keys().copied().collect::<Vec<_>>(), ["2020-01-02-same.md", "2021-01-02-same-2.md"]);
    assert!(texts["2021-01-02-same-2.md"].contains("- /2021/01/02/same.html"));
}

#[test]
fn a_draft_with_the_name_of_a_page_comes_too_and_leaves_it_the_name() {
    let post = |says: &str| format!("---\n{says}\nslug: same\n---\nhi\n");
    let (draft, open) = (post("date: 2020-01-02\ndraft: true"), post("date: 2021-01-02"));
    let settings = ("hugo.toml", "[permalinks]\nposts = '/:year/:slug/'\n");
    for files in [
        [("content/posts/a.md", &*draft), ("content/posts/b.md", &*open)],
        [("content/posts/a.md", &*open), ("content/posts/b.md", &*draft)],
    ] {
        let (_, all) = carried(&[settings, files[0], files[1]]);
        let texts = texts(&all);
        let held = |name: &str| site::Front::held(texts[name]);
        assert_eq!((held("posts/same.md"), held("posts/same-2.md"), all.without.len()), (false, true, 0));
    }
}
