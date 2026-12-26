mod body;
mod drafts;
mod feed;
mod hidden;
mod hugo;
mod jekyll;
mod links;
mod manuals;
mod markup;
mod obsidian;
mod others;
mod ruled;
mod seats;
mod settings;
mod shortcodes;

use std::collections::BTreeMap;

use site::{Limits, Scan};

use crate::{Carried, Engine};

/// What a folder with these files becomes, and what it was taken for.
fn carried(files: &[(&str, &str)]) -> (Engine, Carried) {
    let read = |mut scan: Scan, wanted: &dyn Fn(&str) -> bool| {
        for (name, text) in files.iter().filter(|(name, _)| wanted(name)) {
            scan.file(name, text.as_bytes().to_vec()).unwrap();
        }
        scan.finish()
    };
    let tree = read(Scan::new(Limits::NONE), &|_| true);
    let engine = Engine::of(&tree).unwrap();
    let hidden = engine.hidden();
    let hidden = read(Scan::new(Limits::NONE).open(), &|name| hidden.iter().any(|path| path.as_str() == name));
    (engine, Carried::from(engine, &tree.with(hidden)))
}

fn texts(carried: &Carried) -> BTreeMap<&str, &str> {
    carried.files.iter().map(|(path, bytes)| (path.as_str(), std::str::from_utf8(bytes).unwrap())).collect()
}

fn left(carried: &Carried) -> Vec<&str> {
    let mut left: Vec<&str> = carried.lost.iter().chain(&carried.left).map(model::Path::as_str).collect();
    left.sort_unstable();
    left
}

#[test]
fn a_folder_with_nothing_written_is_for_no_program() {
    let mut scan = Scan::new(Limits::NONE);
    scan.file("a.png", b"png".to_vec()).unwrap();
    assert_eq!(Engine::of(&scan.finish()), None);
    let mut scan = Scan::new(Limits::NONE);
    for (name, text) in [("a.md", "# A"), ("_ink.toml", "")] {
        scan.file(name, text.as_bytes().to_vec()).unwrap();
    }
    assert_eq!(Engine::of(&scan.finish()), None, "it is for ink already");
}

#[test]
fn a_rule_at_the_top_of_a_text_is_not_taken_for_front_matter() {
    let (_, carried) = carried(&[(".obsidian/app.json", ""), ("a.md", "---\nx: 1\n---\n---\nHi.\n---\n")]);
    assert_eq!(texts(&carried).get("a.md"), Some(&"\n---\nHi.\n---\n"));
}

#[test]
fn a_config_with_a_mistake_is_named_and_the_rest_still_comes() {
    let (engine, carried) = carried(&[("hugo.toml", "title = \n"), ("content/a.md", "hi")]);
    assert_eq!(engine, Engine::Hugo);
    let broken: Vec<_> = carried.broken.iter().map(model::Path::as_str).collect();
    assert_eq!((broken, left(&carried)), (vec!["hugo.toml"], Vec::new()));
    assert!(texts(&carried).contains_key("a.md"));
}

#[test]
fn what_has_no_place_in_ink_is_named() {
    let config = "theme = \"x\"\ntitle = \"t\"\n[menu]\nmain = 1\n[params]\nauthor = \"w\"\nsocial = 1\n";
    let page = "---\ncategories: [a]\n---\n{{< highlight go \"linenos=true\" >}}\nx\n{{< /highlight >}}\n";
    let (_, carried) = carried(&[("hugo.toml", config), ("content/a.md", page)]);
    assert_eq!(carried.settings, ["menu", "params.social", "theme"]);
    assert_eq!((carried.filed, carried.plainer), (1, 1));
}

#[test]
fn writings_that_stay_behind_are_named_apart_from_other_files() {
    let (_, carried) =
        carried(&[("hugo.toml", ""), ("a.mdx", "x"), ("b.md", "x"), ("c.txt", "x"), ("content/d.md", "x")]);
    let names = |paths: &[model::Path]| paths.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        (names(&carried.lost), names(&carried.left)),
        (vec!["a.mdx".into(), "b.md".into()], vec!["c.txt".into()])
    );
}

proptest::proptest! {
    #[test]
    fn any_text_is_carried_without_panicking(text in "(</?(p|b|a href=|table|td|ul|li|pre|code|br)>?|[-+{}<>%=\\[\\]()|#!`\"' \n/a-c.:]|\u{e9}|\\PC){0,200}") {
        for (config, page) in [("hugo.toml", "content/a/b.md"), ("_config.yml", "_posts/2026-01-02-b.md"), (".obsidian/app.json", "b.md")] {
            let (_, carried) = carried(&[(config, ""), (page, &text)]);
            proptest::prop_assert_eq!(carried.writings, 1);
        }
    }
}
