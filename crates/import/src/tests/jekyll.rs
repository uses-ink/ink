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
        ("about.md", "---\nredirect_from: [/me/, /about.html]\n---\n"),
        ("bad.md", "---\ntitle: Hello: World: x\n---\nhi\n"),
        ("_posts/2024-02-02-may.md", "---\ndate: May 6, 2024\n---\n"),
    ]);
    let texts = texts(&carried);
    let lake = texts["walks/2024/2024-01-01-lake.md"];
    assert!(lake.contains("- /walks/2024/01/02/lake.html\n") && lake.contains("[a](/about.md)"), "{lake}");
    assert_eq!(texts["about.md"].matches("/about.html").count(), 1, "{}", texts["about.md"]);
    assert_eq!(carried.unread.iter().map(model::Path::as_str).collect::<Vec<_>>(), ["bad.md"]);
    assert!(carried.keys.contains_key("date"), "a day nobody can read is told of");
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
