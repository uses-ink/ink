use super::{carried, left, texts};
use crate::Engine;

#[test]
fn a_site_of_jekyll_becomes_a_folder() {
    let (engine, carried) = carried(&[
        ("_config.yml", "title: Gears\nauthor:\n  name: Wren\nurl: https://wren.test\nbaseurl: \"\"\n"),
        ("index.md", "---\nlayout: home\n---\n"),
        ("README.md", "# The repo\n"),
        ("about.markdown", "---\ntitle: About\npermalink: /me/\n---\nme\n"),
        ("LICENSE.md", "mine\n"),
        (
            "_posts/2024-05-06-ridge.md",
            "---\nlayout: post\ndate: 2024-05-06 23:33:00 +0800\ncategories: hills walks\n---\n![x]({{ site.baseurl }}/a.png){: .wide } [l]({% post_url 2024-01-01-lake %}) [m](/me/)\n",
        ),
        (
            "_posts/2024-01-01-lake.md",
            "---\ndate: 2024-01-02\npublished: false\n---\n{% highlight ruby %}\nputs \"{{ x }}\"\n{% endhighlight %}\n{% raw %}{{ y }}{% endraw %}{% comment %}no{% endcomment %}\n[r][r]\n\n[r]: /hills/walks/2024/05/06/ridge.html\n",
        ),
        ("_drafts/someday.md", "---\ntitle: Someday\n---\n"),
        ("_layouts/post.html", "x"),
        ("a.png", "png"),
    ]);
    assert_eq!(engine, Engine::Jekyll);
    let texts = texts(&carried);
    assert_eq!(texts["_ink.toml"], "title = \"Gears\"\nauthor = \"Wren\"\n");
    assert_eq!(texts["about.md"], "---\ntitle: About\naliases:\n- /me/\n---\n\nme\n");
    let ridge = texts["2024-05-06-ridge.md"];
    assert!(!ridge.contains("date:"), "its name says it: {ridge}");
    assert!(ridge.contains("- hills\n- walks\n") && ridge.contains("- /hills/walks/2024/05/06/ridge.html"), "{ridge}");
    assert!(ridge.ends_with("![x](a.png) [l](2024-01-01-lake.md) [m](about.md)\n"), "{ridge}");
    let lake = texts["2024-01-01-lake.md"];
    assert!(lake.contains("draft: true") && lake.contains("2024-01-02"), "{lake}");
    assert!(lake.contains("\n```ruby\nputs \"{{ x }}\"\n```\n{{ y }}\n[r](2024-05-06-ridge.md)\n"), "{lake}");
    assert!(texts["someday.md"].contains("draft: true"));
    assert_eq!(left(&carried), ["LICENSE.md", "README.md", "_layouts/post.html"]);
}

#[test]
fn what_is_made_of_something_else_stays_as_written() {
    let text = "{{ post.url | relative_url }} {{ site.url | append: '/feed' }} {{ '/a b' | relative_url }} {{ 'x' | upcase }}\n";
    let (_, carried) = carried(&[("_config.yml", ""), ("_posts/2024-01-01-a.md", text)]);
    let expected = "{{ post.url | relative_url }} {{ site.url | append: '/feed' }} /a b {{ 'x' | upcase }}\n";
    assert!(texts(&carried)["2024-01-01-a.md"].ends_with(expected), "{:?}", texts(&carried));
}

#[test]
fn an_old_address_is_the_one_jekyll_gave() {
    let (_, carried) = carried(&[
        ("_config.yml", "url: https://wren.test\nbaseurl: /blog\n"),
        ("walks/_posts/2024/2024-01-01-lake.md", "---\ndate: 2024-01-02\n---\n[a](https://wren.test/about.html)\n"),
        ("about.md", "---\nredirect_from: [/me/, /about.html]\n---\nme\n"),
        ("bad.md", "---\ntitle: Hello: World: x\n---\nhi\n"),
        ("_posts/2024-02-02-may.md", "---\ndate: some day in May\n---\n"),
    ]);
    let texts = texts(&carried);
    let lake = texts["walks/2024/2024-01-01-lake.md"];
    assert!(lake.contains("- /walks/2024/01/02/lake.html\n") && lake.contains("[a](/about.md)"), "{lake}");
    assert_eq!(texts["about.md"].matches("/about.html").count(), 1, "{}", texts["about.md"]);
    assert_eq!(carried.unread.iter().map(model::Path::as_str).collect::<Vec<_>>(), ["bad.md"]);
    assert!(carried.doubted.contains_key("some day in May"), "a day nobody can read is told of");
}

#[test]
fn settings_that_cannot_be_read_are_left_behind_by_name() {
    let (_, carried) = carried(&[("_config.yml", "a: b: c\n"), ("_posts/2024-01-01-a.md", "x\n")]);
    assert_eq!(carried.broken.iter().map(model::Path::as_str).collect::<Vec<_>>(), ["_config.yml"]);
}

#[test]
fn a_repository_with_only_a_readme_has_it_for_a_home_page() {
    let (_, carried) =
        carried(&[("_config.yml", "permalink: pretty\n"), ("README.md", "# Hi\n"), ("a.md", "---\n---\nx\n")]);
    assert_eq!(texts(&carried).into_iter().collect::<Vec<_>>(), [("README.md", "# Hi\n"), ("a.md", "x\n")]);
}

#[test]
fn a_block_of_code_that_began_in_a_line_is_on_lines_of_its_own() {
    let post = "Oil it. {% highlight ruby %}\nputs 1\n{% endhighlight %} Done.\n";
    let (_, carried) = carried(&[("_config.yml", ""), ("_posts/2024-01-01-a.md", post)]);
    let text = texts(&carried)["2024-01-01-a.md"].to_owned();
    assert!(text.contains("Oil it. \n\n```ruby\nputs 1\n```\n\n Done."), "{text:?}");
}

#[test]
fn collections_with_pages_come_along() {
    let config = concat!(
        "permalink: pretty\ninclude: [_pages]\ncollections:\n  tabs: {output: true}\n  walks: {output: true}\n",
        "  recipes: {output: true, permalink: \"/:collection/:name/\"}\n  quotes: {}\n",
        "defaults:\n- scope: {path: \"\", type: posts}\n  values: {permalink: \"/posts/:title/\"}\n",
        "- scope: {path: \"\", type: tabs}\n  values: {permalink: \"/:title/\"}\n",
    );
    let (_, carried) = carried(&[
        ("_config.yml", config),
        ("_tabs/about.md", "---\nicon: x\n---\nme\n"),
        ("_pages/now.md", "---\npermalink: /doing/\n---\nthis\n"),
        ("_walks/hills/ridge.md", "---\ndate: 2024-05-06\n---\n[a](/about/)\n"),
        ("_walks/hills/a.png", "png"),
        ("_recipes/soup.md", "---\ntitle: Soup\n---\nboil\n"),
        ("_quotes/one.md", "---\n---\nsaid\n"),
        ("_posts/2024-01-01-lake.md", "---\ntitle: Lake\n---\nwet\n"),
    ]);
    let texts = texts(&carried);
    assert_eq!(texts["about.md"], "me\n", "its address is the one it had");
    assert_eq!(texts["now.md"], "---\naliases:\n- /doing/\n---\n\nthis\n");
    let walk = texts["walks/hills/ridge.md"];
    assert!(walk.contains("2024-05-06") && walk.contains("- /walks/hills/ridge.html\n"), "{walk}");
    assert!(walk.ends_with("[a](/about.md)\n") && texts.contains_key("walks/hills/a.png"), "{walk}");
    assert_eq!(texts["recipes/soup.md"], "---\ntitle: Soup\n---\n\nboil\n");
    assert!(texts["2024-01-01-lake.md"].contains("- /posts/lake/"), "{texts:?}");
    assert_eq!(left(&carried), ["_quotes/one.md"], "Jekyll makes no page of it either");
}

#[test]
fn a_link_with_or_without_html_at_its_end_finds_the_page() {
    let ridge = "---\ntitle: Ridge\n---\n[a](/2024/01/01/lake) [b](/2024/01/01/lake.html) [c](../about.html) [d](/gone.html) [e](/old.xml) [f](/atom.xml)\n";
    let (_, carried) = carried(&[
        ("_config.yml", "title: Wren\nurl: https://wren.test\nfeed: {path: old.xml}\n"),
        ("_posts/2024-01-01-lake.md", "---\ntitle: Lake\n---\nlake\n"),
        ("_posts/2024-01-02-ridge.md", ridge),
        ("about.md", "---\ntitle: About\npermalink: /me/\n---\nme\n"),
    ]);
    let texts = texts(&carried);
    let ridge = texts.values().find(|text| text.contains("Ridge")).unwrap();
    assert!(
        ridge.contains("lake.md) [b](") && ridge.contains("about.md) [d](/gone.html) [e](/feed.xml) [f](/atom.xml)"),
        "{ridge}"
    );
    assert!(!ridge.contains("/lake)") && !ridge.contains("lake.html"), "{ridge}");
}

#[test]
fn a_setting_that_is_there_twice_counts_as_it_was_last() {
    let config = "permalink: pretty\npermalink: /old/:title/\ncollections:\n  poems:\n    output: true\n";
    let (_, carried) = carried(&[("_config.yml", config), ("_poems/a.md", "oh\n"), ("_posts/2024-01-01-b.md", "x\n")]);
    let texts = texts(&carried);
    assert!(texts["poems/a.md"].ends_with("oh\n"), "{texts:?}");
    assert!(texts["2024-01-01-b.md"].contains("- /old/b/\n"), "{texts:?}");
}

#[test]
fn a_link_to_a_post_finds_it_whatever_its_name_ends_in() {
    let post = "[a]({% post_url 2024-01-01-a %}) [b]({% post_url 2024-01-02-b %}) [c]({% post_url 2024-01-03-c %})\n";
    let (_, carried) = carried(&[
        ("_config.yml", ""),
        ("_posts/2024-01-01-a.md", "a\n"),
        ("_posts/2024-01-02-b.markdown", "b\n"),
        ("_posts/2024-02-01-links.markdown", post),
    ]);
    let links = texts(&carried)["2024-02-01-links.md"];
    assert!(links.ends_with("[a](2024-01-01-a.md) [b](2024-01-02-b.md) [c](/_posts/2024-01-03-c)\n"), "{links}");
}

#[test]
fn a_page_says_what_its_front_matter_does() {
    let post = "---\ntitle: Oil *it*\nby: Wren\ntags: [a, b]\n---\n{{ page.title }}\n===\n{{ page.by }} {{page.tags}} {{ page.gone }} {{ page.by | upcase }}\n";
    let (_, carried) = carried(&[("_config.yml", ""), ("_posts/2024-01-01-a.md", post)]);
    let text = texts(&carried)["2024-01-01-a.md"].to_owned();
    assert!(text.ends_with("Oil *it*\n===\nWren {{page.tags}} {{ page.gone }} {{ page.by | upcase }}\n"), "{text}");
    assert_eq!(carried.doubted.into_keys().collect::<Vec<_>>(), ["page.by", "page.gone", "page.tags"]);
}

#[test]
fn what_stands_after_plain_words_in_curly_brackets_is_words() {
    let post = "{:.wide}\na *b*{:.c} d {:ok, e}\n\n- {:.f} g\n";
    let (_, carried) = carried(&[("_config.yml", ""), ("_posts/2024-01-01-a.md", post)]);
    assert!(texts(&carried)["2024-01-01-a.md"].ends_with("\na *b* d {:ok, e}\n\n-  g\n"), "{carried:?}");
}
