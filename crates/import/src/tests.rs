mod hugo;
mod jekyll;
mod obsidian;

use std::collections::BTreeMap;

use site::{Limits, Scan};

use crate::{Carried, Engine};

/// What a folder with these files becomes, and what it was taken for.
fn carried(files: &[(&str, &str)]) -> (Engine, Carried) {
    let mut scan = Scan::new(Limits::NONE);
    for (name, text) in files {
        scan.file(name, text.as_bytes().to_vec()).unwrap();
    }
    let tree = scan.finish();
    let engine = Engine::of(&tree).unwrap();
    (engine, Carried::from(engine, &tree))
}

fn texts(carried: &Carried) -> BTreeMap<&str, &str> {
    carried.files.iter().map(|(path, bytes)| (path.as_str(), std::str::from_utf8(bytes).unwrap())).collect()
}

fn left(carried: &Carried) -> Vec<&str> {
    carried.left.iter().map(model::Path::as_str).collect()
}

#[test]
fn a_folder_of_nobody_is_not_guessed_at() {
    let mut scan = Scan::new(Limits::NONE);
    scan.file("a.md", b"# A".to_vec()).unwrap();
    assert_eq!(Engine::of(&scan.finish()), None);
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
    let config = "theme = \"x\"\ntitle = \"t\"\n[menu]\n[params]\nauthor = \"w\"\nsocial = 1\n";
    let page = "---\ncategories: [a]\n---\n{{< highlight go \"linenos=true\" >}}\nx\n{{< /highlight >}}\n";
    let (_, carried) = carried(&[("hugo.toml", config), ("content/a.md", page)]);
    assert_eq!(carried.settings, ["menu", "params.social", "theme"]);
    assert_eq!((carried.filed, carried.plainer), (1, 1));
}

proptest::proptest! {
    #[test]
    fn any_text_is_carried_without_panicking(text in "([-+{}<>%=\\[\\]()|#!`\"' \n/a-c.:]|\u{e9}|\\PC){0,200}") {
        for (config, page) in [("hugo.toml", "content/a/b.md"), ("_config.yml", "_posts/2026-01-02-b.md"), (".obsidian/app.json", "b.md")] {
            let (_, carried) = carried(&[(config, ""), (page, &text)]);
            proptest::prop_assert_eq!(carried.writings, 1);
        }
    }
}

/// The files that may show what was hidden, of a folder with these.
fn doubted(files: &[(&str, &str)]) -> Vec<String> {
    carried(files).1.doubted.iter().map(ToString::to_string).collect()
}

#[test]
fn what_may_show_what_was_hidden_is_named() {
    let hugo = ("hugo.toml", "title = \"t\"\n");
    let texts = [
        "---\npassword: x\n---\nhi",
        "---\nexpiryDate: 2020-01-01\n---\nhi",
        "---\nbuild: {render: never}\n---\nhi",
        "---\nheadless: true\n---\nhi",
        "one <span hidden>hi</span>",
        "<div style=\"display: none\">\n\nhi\n\n</div>",
        "{{< lock \"pw\" >}}\nhi\n{{< /lock >}}",
        "{{% lock %}}hi{{% /lock %}}",
        "one $ {{/* hi */}} $ two",
    ];
    for text in texts {
        assert_eq!(doubted(&[hugo, ("content/a.md", text)]), ["content/a.md"], "{text}");
    }
    let cascade = ("content/p/_index.md", "---\ncascade: {draft: true}\n---\n");
    assert_eq!(doubted(&[hugo, cascade, ("content/p/a.md", "hi")]), ["content/p/_index.md"]);
    assert_eq!(doubted(&[("hugo.toml", "[cascade]\ndraft = true\n"), ("content/a.md", "hi")]), ["hugo.toml"]);
    let both = ("content/p/_index.md", "---\ndraft: true\ncascade: {draft: true}\n---\n");
    assert_eq!(doubted(&[hugo, both, ("content/p/a.md", "hi")]), ["content/p/_index.md"]);
    let part = ("config/_default/cascade.toml", "draft = true\n");
    assert_eq!(doubted(&[hugo, part, ("content/a.md", "hi")]), ["config/_default/cascade.toml"]);
    let jekyll = |config: &str, text: &str| doubted(&[("_config.yml", config), ("old/a.md", text)]);
    for config in ["exclude: [old/a.md]", "exclude: ['old/*.md']", "exclude: ['ol?/[ab].md']", "exclude: ['**/a.md']"] {
        assert_eq!(jekyll(config, "---\n---\nhi"), ["old/a.md"], "{config}");
    }
    // A folder once, whatever is in it.
    for config in ["exclude: [old]", "exclude: [./old/]", "exclude: old"] {
        let files = [("_config.yml", config), ("old/a.md", "---\n---\nhi"), ("old/b.pdf", "pdf")];
        assert_eq!(doubted(&files), ["old"], "{config}");
    }
    // A name is the start of any, and a star at the end says no more than that.
    for config in ["exclude: [ol]", "exclude: [old/]", "exclude: ['old/*']", "exclude: ['o**']"] {
        assert_eq!(jekyll(config, "---\n---\nhi"), ["old"], "{config}");
    }
    let plans = [("_config.yml", "exclude: [secret]"), ("secret-plans.md", "---\n---\nhi")];
    assert_eq!(doubted(&plans), ["secret-plans.md"]);
    let defaults = "defaults:\n- scope: {path: old}\n  values: {published: false}\n";
    assert_eq!(jekyll(defaults, "---\n---\nhi"), ["_config.yml"]);
    for text in ["{::comment}\nhi\n{:/comment}", "a {::comment}hi{:/} b", "$5 {% comment %}hi{% endcomment %} or 10$"] {
        assert_eq!(jekyll("title: t", &format!("---\n---\n{text}")), ["old/a.md"], "{text}");
    }
    assert_eq!(doubted(&[(".obsidian/app.json", "{}"), ("a.md", "one %%hi")]), ["a.md"]);
}

#[test]
fn what_shows_nothing_hidden_is_not_named() {
    let hugo = ("hugo.toml", "title = \"t\"\n");
    for text in [
        "---\npassword: x\ndraft: true\n---\nhi",
        "---\nprivate: false\n---\nhi",
        "---\npassword: x\ndraft: \"true\"\n---\nhi",
        "---\npassword: x\ndraft: 1\n---\nhi",
        "+++\npassword = \"x\"\ndraft = \"T\"\n+++\nhi",
        "{{< gallery >}} <b>hi</b>",
        "{{< youtube x >}} {{< highlight go >}}\nx\n{{< /highlight >}}",
    ] {
        assert_eq!(doubted(&[hugo, ("content/a.md", text)]), [""; 0], "{text}");
    }
    let config = "exclude: [ld, older, old/b, 'x*']\ndefaults:\n- values: {layout: post}\n";
    let text = "---\n---\nhi\n{: .loud }\n{% comment %}x{% endcomment %}{% include a.html %}";
    assert_eq!(doubted(&[("_config.yml", config), ("old/a.md", text)]), [""; 0]);
    assert_eq!(doubted(&[(".obsidian/app.json", "{}"), ("a.md", "one %%hi%% two")]), [""; 0]);
}
