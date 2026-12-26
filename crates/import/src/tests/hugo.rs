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
    assert_eq!(texts["_ink.toml"], "title = \"Gears\"\nlang = \"en-gb\"\nauthor = \"Wren\"\n");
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
    assert!(lake.contains("- /old-lake") && lake.ends_with("[r](ridge.md)  [w](/about.md)\n"), "{lake}");
    assert!(texts["notes/n.md"].contains("- /2023/n/"), "{}", texts["notes/n.md"]);
    assert_eq!(
        texts["fr/posts/lake.md"], "---\ntitle: Lac\n---\n\n",
        "its address has the language first, here as there"
    );
    assert!(texts.contains_key("img/b.png"));
    assert_eq!(left(&carried), ["layouts/x.html", "static/app.js"]);
    assert_eq!(carried.keys.into_iter().collect::<Vec<_>>(), [("weight".to_owned(), 1)]);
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
        "{{< youtube abc >}} {{% notice %}}hm{{% /notice %}} `{{< youtube no >}}`\n",
    );
    let (_, carried) = carried(&[CONFIG, ("content/a/x.md", text), ("static/b.png", "png")]);
    let expected = concat!(
        "![a hill](/b.png \"it \\ is\")\n\n",
        "[![](/b.png)](https://a.test/)\n\n",
        "````go\n{{ x }}\n```\n````\n\n",
        "<https://www.youtube.com/watch?v=abc> {{% notice %}}hm{{% /notice %}} `{{< youtube no >}}`\n",
    );
    assert_eq!(texts(&carried)["a/x.md"], expected);
}

#[test]
fn a_ref_from_a_folder_finds_the_page_at_the_top_and_fences_that_say_more_are_counted() {
    let post = "[about]({{< ref \"about.md\" >}})\n\n```go {linenos=true}\nx := 1\n```\n";
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/posts/a.md", post), ("content/about.md", "Me.\n")]);
    let text = texts(&carried)["posts/a.md"].to_owned();
    assert!(text.contains("[about](/about.md)"), "{text:?}");
    assert_eq!(carried.plainer, 1);
}
