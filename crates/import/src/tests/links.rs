use super::{carried, texts};

/// Where links in a page of Hugo lead, once they are written for ink, with this text in `b.md`.
fn links(written: &[&str], b: &str) -> Vec<String> {
    let page: Vec<String> = written.iter().map(|to| format!("[x]({to})")).collect();
    let page = page.join("\n");
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", &page), ("content/b.md", b)]);
    let lines = texts(&carried)["a.md"].lines().map(str::to_owned).collect::<Vec<_>>();
    lines.iter().map(|line| line.trim_start_matches("[x](").trim_end_matches(')').to_owned()).collect()
}

#[test]
fn a_name_above_a_heading_is_that_of_the_heading() {
    let b = concat!(
        "<a id=\"near\"></a>\n\n## First one\n\n<a name=\"lost\"></a>\n\nWords.\n\n## Second\n\n",
        "<h2 id=\"typed\">Third <span id=\"in\">of</span> all</h2>\n",
    );
    let said = links(&["b.md#near", "b.md#lost", "b.md#typed"], b);
    assert_eq!(said, ["b.md#first-one", "b.md#lost", "b.md#third-of-all"]);
}

#[test]
fn headings_alike_are_told_apart_by_their_names() {
    let b = "## Same {#x}\n\n## Same {#y}\n\n## Same {#z}\n\n## Same {#last}\n";
    let said = links(&["b.md#x", "b.md#y", "b.md#z", "b.md#last"], b);
    assert_eq!(said, ["b.md#same", "b.md#same-2", "b.md#same-3", "b.md#same-4"]);
}

#[test]
fn an_anchor_of_other_signs_is_found_by_its_letters_when_only_one_has_them() {
    let b = "## This & that\n\n## A BC\n\n## AB C\n\nText.\n";
    let said = links(&["b.md#thisthat", "b.md#abc", "b.md#nothing"], b);
    assert_eq!(said, ["b.md#this-that", "b.md#abc", "b.md#nothing"]);
}

#[test]
fn a_name_in_two_folders_is_that_of_the_first_and_one_page_is_found_by_many_names() {
    let files = [
        (".obsidian/app.json", "{}"),
        ("a/Lake.md", "first\n"),
        ("b/Lake.md", "second\n"),
        ("c.md", "[[Lake]] ![[Lake]] ![[w.png]]\n"),
        ("d/w.png", "png"),
    ];
    let (_, carried) = carried(&files);
    assert_eq!(texts(&carried)["c.md"], "[Lake](/a/Lake.md) [Lake](/a/Lake.md) ![](/d/w.png)\n");
}

#[test]
fn a_link_that_says_where_to_look_is_not_looked_for_elsewhere() {
    let (_, carried) = carried(&[
        ("hugo.toml", ""),
        ("content/a/b.md", "[1](lake) [2](/lake) [3](./lake) [4](x:lake) [5](c/lake)\n"),
        ("content/d/lake.md", "x\n"),
    ]);
    assert_eq!(texts(&carried)["a/b.md"], "[1](/d/lake.md) [2](/lake) [3](./lake) [4](x:lake) [5](c/lake)\n");
}

#[test]
fn what_looks_like_a_link_and_is_none_stays() {
    let text = concat!(
        "<https://wren.test/b/> $x[a](b.md)$ `[a](b.md)`\n\n",
        "|a|b|\n|---|---|\n|[one](b.md)|two|\n\nThe end.[^1]\n\n[^1]: By [Wren](b.md).\n",
    );
    let (_, carried) = carried(&[
        ("hugo.toml", "baseURL = \"https://wren.test/\"\n"),
        ("content/c/a.md", text),
        ("content/c/b.md", "---\nslug: d\nurl: /b/\n---\nx\n"),
    ]);
    let expected = text.replace("one](b.md)", "one](d.md)").replace("Wren](b.md)", "Wren](d.md)");
    assert_eq!(texts(&carried)["c/a.md"], expected);
}

#[test]
fn what_stands_behind_a_heading_in_curly_brackets_is_no_word_of_it() {
    let text = "## One {#a}\n\n## Two {.wide}\n\n## Three {n=1}\n\n## Four {words}\n";
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", text)]);
    assert_eq!(texts(&carried)["a.md"], "## One\n\n## Two\n\n## Three\n\n## Four {words}\n");
}

#[test]
fn only_some_programs_look_for_a_page_elsewhere() {
    let text = "[1](lake) [2](b.md)\n";
    let (_, carried) = carried(&[("c/a.md", text), ("d/lake.md", "x\n"), ("b.md", "x\n")]);
    assert_eq!(texts(&carried)["c/a.md"], text);
}

#[test]
fn a_picture_is_named_with_its_end_and_a_link_may_be_in_a_table() {
    let own = |front: &str| {
        let page = format!("---\n{front}\n---\nx\n");
        let (_, carried) = carried(&[(".obsidian/app.json", "{}"), ("a.md", &page), ("in/Lake.png", "png")]);
        texts(&carried)["a.md"].to_owned()
    };
    assert_eq!(own("cover: Lake.png"), "---\nimage: /in/Lake.png\n---\n\nx\n");
    assert_eq!(own("look:\n  at: \"[[Lake.png]]\""), "---\nimage: /in/Lake.png\n---\n\nx\n");
    assert_eq!(own("cover: Lake"), "x\n");
}
