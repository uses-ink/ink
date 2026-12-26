use super::{carried, left, texts};
use crate::Engine;

const CONFIG: (&str, &str) = (
    "hugo.toml",
    "title = \"Gears\"\nbaseURL = \"https://wren.test/\"\nlanguageCode = \"en-gb\"\n[params]\nauthor = \"Wren\"\n[languages.en]\n[languages.fr]\n[permalinks]\nnotes = \"/:year/:slug/\"\n",
);

#[test]
fn a_site_of_hugo_becomes_a_folder() {
    let (engine, carried) = carried(&[
        CONFIG,
        ("content/_index.md", "---\ntitle: Home\n---\nhi\n"),
        ("content/about.md", "+++\ntitle = \"About\"\ndate = 2020-01-02T10:00:00Z\nweight = 3\n+++\n\nme\n"),
        (
            "content/posts/ridge/index.md",
            "---\ntitle: \"Ridge: six\"\ndate: 2024-05-06T07:08:09+02:00\ncategories: [Hills]\ntags: [walks, Hills]\ncover: {image: a.png, alt: x}\ndraft: true\ntoc: false\n---\n![top](a.png) [lake](../lake/) [lake](/posts/lake#cold)\n",
        ),
        ("content/posts/ridge/a.png", "png"),
        (
            "content/posts/lake.md",
            "---\ndate: 2024-01-01\nslug: the-lake\nurl: /old-lake\n---\n[r]({{< ref \"ridge\" >}}) <!--more--> [w](https://wren.test/about/)\n",
        ),
        ("content/posts/lake.fr.md", "---\ntitle: Lac\n---\n"),
        ("content/notes/n.md", "---\ndate: 2023-02-03\n---\n"),
        ("static/img/b.png", "png"),
        ("static/app.js", "js"),
        ("layouts/x.html", "html"),
    ]);
    assert_eq!(engine, Engine::Hugo);
    let texts = texts(&carried);
    assert_eq!(
        texts["_ink.toml"],
        "title = \"Gears\"\nlang = \"en-gb\"\nauthor = \"Wren\"\naliases = [\"/index.xml\"]\n"
    );
    assert_eq!(texts["_index.md"], "---\ntitle: Home\n---\n\nhi\n");
    assert_eq!(texts["about.md"], "---\ntitle: About\n---\n\nme\n", "a page at the root is no post");
    let ridge = texts["posts/ridge.md"];
    for said in [
        "title: \"Ridge: six\"",
        "2024-05-06",
        "draft: true",
        "image: /posts/ridge/a.png",
        "contents: false",
        "Hills",
        "walks",
    ] {
        assert!(ridge.contains(said), "{said}: {ridge}");
    }
    assert_eq!(ridge.matches("Hills").count(), 1);
    assert!(ridge.ends_with("![top](/posts/ridge/a.png) [lake](the-lake.md) [lake](the-lake.md#cold)\n"), "{ridge}");
    let lake = texts["posts/the-lake.md"];
    assert!(lake.contains("- /old-lake") && lake.ends_with("[r](ridge.md) <!--more--> [w](/about.md)\n"), "{lake}");
    assert!(texts["notes/n.md"].contains("- /2023/n/"), "{}", texts["notes/n.md"]);
    assert_eq!(
        texts["fr/posts/lake.md"], "---\ntitle: Lac\n---\n\n",
        "its address has the language first, here as there"
    );
    assert!(texts.contains_key("img/b.png"));
    assert_eq!(left(&carried), ["layouts/x.html", "static/app.js"]);
    assert_eq!(carried.keys.into_iter().collect::<Vec<_>>(), [("cover.alt".to_owned(), 1), ("weight".to_owned(), 1)]);
}

#[test]
fn an_old_address_is_the_one_hugo_gave() {
    let page = "---\ntitle: Why the Lake Froze\ndate: 2021-03-04\n---\n";
    let said = "---\ntitle: Other\nslug: said\ndate: 2021-03-04\n---\n";
    let (_, carried) = carried(&[CONFIG, ("content/notes/2020-01-05-lake.md", page), ("content/notes/b.md", said)]);
    let texts = texts(&carried);
    assert!(texts["notes/2020-01-05-lake.md"].contains("- /2021/why-the-lake-froze/"), "{texts:?}");
    assert!(texts["notes/said.md"].contains("- /2021/said/"), "{texts:?}");
}

#[test]
fn shortcodes_with_a_counterpart_become_it() {
    let text = concat!(
        "{{< figure src=\"/b.png\" alt=\"a hill\" caption=\"it \\ is\" >}}\n\n",
        "{{< figure src=\"/b.png\" link=\"https://a.test/\" >}}\n\n",
        "{{< highlight go \"linenos=table\" >}}\n{{ x }}\n```\n{{< /highlight >}}\n\n",
        "{{< youtube abc >}} hm `{{< youtube no >}}`\n",
    );
    let (_, carried) = carried(&[CONFIG, ("content/a/x.md", text), ("static/b.png", "png")]);
    let expected = concat!(
        "![a hill](/b.png)\n\n*it \\ is*\n\n",
        "[![](/b.png)](https://a.test/)\n\n",
        "````go\n{{ x }}\n```\n````\n\n",
        "<https://www.youtube.com/watch?v=abc> hm `{{< youtube no >}}`\n",
    );
    assert_eq!(texts(&carried)["a/x.md"], expected);
}

#[test]
fn settings_in_parts_and_aliases_are_read_as_hugo_does() {
    let page = "---\ntitle: Lake\ndate: 2021-03-04\naliases: [pond, /mere/, /notes/lake]\n---\nwet\n";
    let (engine, carried) = carried(&[
        ("config/_default/config.yml", "title: Gears\n"),
        ("config/_default/permalinks.toml", "notes = \"/:year/:filename/\"\n"),
        ("content/notes/lake.md", page),
        ("static/robots.txt", "User-agent: *\n"),
        ("static/CNAME", "wren.test\n"),
    ]);
    assert_eq!(engine, Engine::Hugo);
    let texts = texts(&carried);
    assert!(
        texts["notes/lake.md"].ends_with("aliases:\n- /notes/pond\n- /mere/\n- /2021/lake/\n---\n\nwet\n"),
        "{texts:?}"
    );
    assert_eq!(left(&carried), ["static/CNAME", "static/robots.txt"], "ink writes its own robots.txt");
}

#[test]
fn links_lead_to_the_heading_they_name() {
    let lake = "---\nslug: deep-lake\ndate: 2024-01-01\n---\n## Cold *water* {#cold .x}\n\n[a](#cold) [b](#Cold_Water) [c](#hm)\n\n<a name=\"n1\"></a>\n\n## 1. Up\n\n<h2 id=\"end\">The end</h2>\n\n[d](#n1) [e](#end) [f](#cold-water)\n";
    let ridge = "[a](../deep-lake/#cold) [b](posts/01-lake/index.md#n1) [c](/posts/deep-lake.html) [d](/gone/)\n";
    let (_, carried) =
        carried(&[CONFIG, ("content/posts/01-lake/index.md", lake), ("content/posts/02-ridge/index.md", ridge)]);
    let texts = texts(&carried);
    let lake = texts["posts/deep-lake.md"];
    assert!(lake.contains("## Cold *water*\n\n[a](#cold-water) [b](#Cold_Water) [c](#hm)\n"), "{lake}");
    assert!(lake.ends_with("[d](#1-up) [e](#the-end) [f](#cold-water)\n"), "{lake}");
    assert_eq!(
        texts["posts/02-ridge.md"],
        "[a](deep-lake.md#cold-water) [b](deep-lake.md#1-up) [c](/posts/deep-lake.html) [d](/gone/)\n"
    );
}

#[test]
fn a_ref_from_a_folder_finds_the_page_at_the_top_and_fences_that_say_more_are_counted() {
    let post = "[about]({{< ref \"about.md\" >}})\n\n```go {linenos=true}\nx := 1\n```\n";
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/posts/a.md", post), ("content/about.md", "Me.\n")]);
    let text = texts(&carried)["posts/a.md"].to_owned();
    assert!(text.contains("[about](/about.md)"), "{text:?}");
    assert_eq!(carried.plainer, 1);
}

#[test]
fn a_ref_finds_a_page_by_its_name_in_any_folder() {
    let post = "[a]({{< ref \"Ridge\" >}}) [b]({{< relref \"lake.md#Cold\" >}}) [c]({{< ref \"gone\" >}})\n";
    let (_, carried) = carried(&[
        ("hugo.toml", "locale = \"fr\"\n"),
        ("content/now.md", post),
        ("content/walks/ridge/index.md", "up\n"),
        ("content/walks/old/lake.md", "## Cold\n"),
    ]);
    let texts = texts(&carried);
    assert_eq!(texts["now.md"], "[a](/walks/ridge.md) [b](/walks/old/lake.md#cold) [c](gone)\n");
    assert_eq!(texts["_ink.toml"], "lang = \"fr\"\naliases = [\"/index.xml\"]\n");
}

#[test]
fn no_alias_is_the_address_a_page_has() {
    let page = "---\naliases: [/post/x, /post/x/, /Old/]\n---\nx\n";
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/post/x.md", page)]);
    assert_eq!(texts(&carried)["post/x.md"], "---\naliases:\n- /Old/\n---\n\nx\n");
}
