use super::{carried, texts};

/// A folder of each program with a page of this name: its settings, and where its posts are.
const HUGO: (&str, &str, &str) = ("hugo.toml", "content/posts/a.md", "posts/a.md");
const HEXO: (&str, &str, &str) = ("_config.yml", "source/_posts/a.md", "a.md");
const JEKYLL: (&str, &str, &str) = ("_config.yml", "_posts/2024-01-01-a.md", "2024-01-01-a.md");
const ASTRO: (&str, &str, &str) = ("astro.config.mjs", "src/content/blog/a.md", "blog/a.md");
const ELEVENTY: (&str, &str, &str) = ("eleventy.config.js", "a.md", "a.md");

/// No program: a folder of markdown.
const PLAIN: (&str, &str, &str) = ("LICENSE", "a.md", "a.md");

/// What a page becomes, without the mark of a draft.
fn own((config, from, to): (&str, &str, &str), page: &str) -> String {
    let (_, carried) = carried(&[(config, ""), (from, page), ("a.png", "png")]);
    texts(&carried)[to].to_owned()
}

/// The text of a page with this one.
fn text(program: (&str, &str, &str), text: &str) -> String {
    let made = own(program, &format!("---\nmood: calm\ntitle: T\n---\n{text}\n"));
    made.split("---\n\n").last().unwrap().trim_end().to_owned()
}

#[test]
fn what_each_manual_has_a_mark_for_is_markdown() {
    for (program, written, made) in [
        (HUGO, "{{< param mood >}}", "calm"),
        (HUGO, "{{< gist wren 12 >}}", "<https://gist.github.com/wren/12>"),
        (HEXO, "{% youtube a1 %}", "<https://www.youtube.com/watch?v=a1>"),
        (HEXO, "{% vimeo 12 %}", "<https://vimeo.com/12>"),
        (HEXO, "{% gist 12 %}", "<https://gist.github.com/12>"),
        (HEXO, "[a]({% asset_path b.pdf %})", "[a](b.pdf)"),
        (HEXO, "{% raw %}{% x %}{% endraw %}", "{% x %}"),
        (JEKYLL, "[a]({% link b/c.pdf %})", "[a](/b/c.pdf)"),
        (JEKYLL, "{% gist wren/12 %}", "<https://gist.github.com/wren/12>"),
        (JEKYLL, "{% comment %}x{% endcomment %}y", "y"),
        (ELEVENTY, "{{ title }} {{ title | upper }}", "T {{ title | upper }}"),
        (ELEVENTY, "{% title %}", "{% title %}"),
        (ELEVENTY, "{% verbatim %}{{ x }}{% endverbatim %}", "{{ x }}"),
    ] {
        assert_eq!(text(program, written), made, "{written}");
    }
}

#[test]
fn a_block_of_code_with_only_its_language_loses_nothing() {
    for (program, code) in [
        (HUGO, "{{< highlight go >}}\nx\n{{< /highlight >}}\n"),
        (HEXO, "{% codeblock lang:go %}\nx\n{% endcodeblock %}\n"),
    ] {
        let (_, carried) = carried(&[(program.0, ""), (program.1, code)]);
        assert_eq!((texts(&carried)[program.2], carried.plainer), ("```go\nx\n```\n", 0));
    }
}

#[test]
fn what_each_manual_calls_a_thing_in_front_matter_is_that_thing() {
    for (program, written, made) in [
        (HUGO, "publishDate: 2024-03-02", "date: 2024-03-02"),
        (HUGO, "date: 2024-03-02\nlastmod: 2024-03-03", "date: 2024-03-02\nupdated: 2024-03-03"),
        (HUGO, "summary: s", "description: s"),
        (HUGO, "categories: [c]", "tags:\n- c"),
        (HEXO, "excerpt: s", "description: s"),
        (HEXO, "toc: true", "contents: true"),
        (HEXO, "tag: t\ncategory: c", "tags:\n- c\n- t"),
        (JEKYLL, "excerpt: s", "description: s"),
        (JEKYLL, "tag: t", "tags:\n- t"),
        (JEKYLL, "redirect_from: /old/", "aliases:\n- /old/\n- /2024/01/01/a.html"),
        (JEKYLL, "slug: b", "aliases:\n- /2024/01/01/b.html"),
        (ASTRO, "pubDate: 2024-03-02\ncategory: c", "date: 2024-03-02\ntags:\n- c"),
        (
            ASTRO,
            "pubDatetime: 2024-03-02T10:00:00Z\nmodDatetime: 2024-03-03T10:00:00Z",
            "date: 2024-03-02\nupdated: 2024-03-03",
        ),
        (PLAIN, "publishedAt: 2024-03-02\nupdatedAt: 2024-03-03", "date: 2024-03-02\nupdated: 2024-03-03"),
        (JEKYLL, "publishedAt: 2030-05-05", "aliases:\n- /2024/01/01/a.html"),
        (ELEVENTY, "date: 2024-03-01\npublishedAt: 2024-03-02", "date: 2024-03-01"),
        (ELEVENTY, "excerpt: s", "description: s"),
        (PLAIN, "summary: s\ntag: t\ncategory: c\ntoc: true", "description: s\ncontents: true\ntags:\n- c\n- t"),
        (PLAIN, "permalink: /b/", "aliases:\n- /b/"),
    ] {
        let page = own(program, &format!("---\n{written}\n---\nx\n")).replace('"', "");
        assert!(page.contains(made), "{written} is\n{page}");
    }
}

#[test]
fn what_astro_reads_is_markdown_and_nothing_else() {
    assert_eq!(text(ASTRO, "{{ x }} {% y %}"), "{{ x }} {% y %}");
    let (_, carried) = carried(&[(ASTRO.0, ""), (ASTRO.1, "---\nslug: b\n---\nx\n")]);
    assert!(carried.coded && texts(&carried).contains_key("blog/b.md"));
}

#[test]
fn what_nobody_was_to_see_in_a_folder_of_markdown_stays_behind() {
    let files =
        [("_a.md", "x\n"), ("_b/c.md", "x\n"), ("_b/README.md", "x\n"), ("README.md", "home\n"), ("d/e.md", "x\n")];
    let (_, carried) = carried(&files);
    assert_eq!(texts(&carried).into_keys().collect::<Vec<_>>(), ["README.md", "d/e.md"]);
    let (_, carried) = super::carried(&[("_config.yml", ""), ("_a.md", "---\n---\nx\n"), ("b.md", "---\n---\nx\n")]);
    assert_eq!(texts(&carried).into_keys().filter(|name| *name != "_ink.toml").collect::<Vec<_>>(), ["b.md"]);
}

#[test]
fn the_day_in_the_name_of_a_file_counts_before_one_that_only_themes_know() {
    let (_, carried) = carried(&[(JEKYLL.0, ""), (JEKYLL.1, "---\npublishedAt: 2030-05-05\n---\nx\n")]);
    assert!(texts(&carried).values().all(|text| !text.contains("2030")));
    assert!(carried.keys.contains_key("publishedAt"), "{:?}", carried.keys);
}
