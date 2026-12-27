use super::{carried, texts};

pub const JEKYLL: (&str, &str) = ("_config.yml", "_posts/2026-01-02-a.md");
pub const HUGO: (&str, &str) = ("hugo.toml", "content/posts/2026-01-02-a.md");
const VAULT: (&str, &str) = (".obsidian/app.json", "2026-01-02-a.md");
pub const HEXO: (&str, &str) = ("_config.yml", "source/_posts/2026-01-02-a.md");
const PLAIN: (&str, &str) = ("README.md", "2026-01-02-a.md");
pub const ELEVENTY: (&str, &str) = ("eleventy.config.js", "2026-01-02-a.md");

/// Whether ink shows somebody the word, and what the import says holds it back.
pub fn shown((config, page): (&str, &str), files: &[(&str, &str)], text: &str) -> (bool, Vec<String>) {
    let mut all = vec![(page, text)];
    if files.iter().all(|(name, _)| *name != config) {
        all.push((config, ""));
    }
    all.extend(files);
    let (_, carried) = carried(&all);
    let shown = texts(&carried).values().any(|text| text.contains("HIDDEN") && !site::Front::held(text));
    let named = |paths: &Vec<model::Path>| paths.iter().any(|path| path.as_str() == page);
    (shown, carried.doubted.into_iter().filter(|(_, paths)| named(paths)).map(|(name, _)| name).collect())
}

#[test]
fn words_that_html_hides_are_held_back() {
    for (hides, by) in [
        ("<div style=\"display:none\">HIDDEN</div>", "display:none"),
        ("<div style=\"color: red; DISPLAY : none !important\">\n\nHIDDEN\n\n</div>", "display:none"),
        ("a <span hidden>HIDDEN</span> b", "hidden"),
        ("<p hidden>HIDDEN</p>", "hidden"),
        ("<section><ul><li hidden>HIDDEN</li></ul></section>", "hidden"),
        ("- one\n\n  <p style='visibility: hidden'>HIDDEN</p>", "visibility:hidden"),
        ("<b style=\"opacity:0.0\">HIDDEN</b>", "opacity:0.0"),
        ("<template>\n\nHIDDEN\n\n</template>", "<template>"),
        ("<dialog><p>HIDDEN</p></dialog>", "<dialog>"),
        ("<style>\n.a { display: none }\n</style>\n\n<p class=\"a\">HIDDEN</p>", "display:none"),
    ] {
        for program in [JEKYLL, HUGO, VAULT, HEXO, ELEVENTY] {
            assert_eq!(shown(program, &[], &format!("{hides}\n")), (false, vec![by.to_owned()]), "{hides}");
        }
    }
    for open in [
        "<div style=\"display:block\">HIDDEN</div>",
        "<p style=\"opacity:0.5\">HIDDEN</p>",
        "<dialog open>HIDDEN</dialog>",
        "`<p hidden>` HIDDEN",
        "```\n<p hidden>HIDDEN</p>\n```",
        "<style>p { color: red }</style>\n\ndisplay:none HIDDEN",
    ] {
        assert_eq!(shown(HUGO, &[], &format!("{open}\n")), (true, Vec::new()), "{open}");
    }
}

#[test]
fn words_a_program_leaves_out_are_on_no_page() {
    let none: &[&str] = &[];
    for (program, text, by) in [
        (JEKYLL, "{::comment}\nHIDDEN\n{:/comment}\n", none),
        (JEKYLL, "{::comment}\n\nHIDDEN\n\n{:/}\n", none),
        (JEKYLL, "a {::comment}HIDDEN{:/comment} b", none),
        (JEKYLL, "one $ {::comment}HIDDEN{:/} $ two", none),
        (JEKYLL, "$5. {% comment %}HIDDEN{% endcomment %} or 10$", none),
        (JEKYLL, "{::odd}HIDDEN{:/odd}", &["odd"]),
        (JEKYLL, "{::comment}HIDDEN", &["comment"]),
        (JEKYLL, "```\n{% comment %}HIDDEN{% endcomment %}\n```", &["comment"]),
        (HUGO, "$x {{< mystery >}}HIDDEN{{< /mystery >}} y$", &["mystery"]),
        (HUGO, "$ {{% comment %}}HIDDEN{{% /comment %}} $", none),
        (JEKYLL, "```\n{% if false %}HIDDEN{% endif %}\n```", &["if"]),
        (JEKYLL, "a `{% if false %}HIDDEN{% endif %}` b", &["if"]),
        (HEXO, "a `{% if false %}HIDDEN{% endif %}` b", &["if"]),
        (HEXO, "~~~\n{% if false %}HIDDEN{% endif %}\n~~~~", &["if"]),
        (HEXO, "    {% if false %}HIDDEN{% endif %}", &["if"]),
        (HEXO, "{% if false %}HIDDEN{% endif %}", &["if"]),
        (ELEVENTY, "```\n{% if false %}HIDDEN{% endif %}\n```", &["if"]),
        (PLAIN, "```\n{% comment %}HIDDEN{% endcomment %}\n```", &["comment"]),
        (PLAIN, "{% if false %}HIDDEN{% endif %}", &["if"]),
        (JEKYLL, "HIDDEN\n{: style=\"display:none\"}", &["display:none"]),
        (JEKYLL, "*HIDDEN*{: hidden=\"hidden\"}", &["hidden"]),
        (JEKYLL, "{% highlight x %}\n{% comment %}HIDDEN{% endcomment %}\n{% endhighlight %}", &["comment"]),
        (JEKYLL, "a <!-- b\n\nHIDDEN --> c", &["<!-- -->"]),
        (VAULT, "==one %%HIDDEN%% two==", none),
        (VAULT, "one %%HIDDEN%% two", none),
        (VAULT, "one %%HIDDEN\n\nmore", &["%% %%"]),
        (VAULT, "a %%b%% c\n\n%%\nHIDDEN", &["%% %%"]),
        (HUGO, "one $ {{/* HIDDEN */}} $ two", &["{{/* */}}"]),
        (HEXO, "a {# HIDDEN #} b", none),
        (ELEVENTY, "a {# HIDDEN #} b", &["{# #}"]),
    ] {
        assert_eq!(shown(program, &[], text), (false, by.iter().map(ToString::to_string).collect()), "{text}");
    }
    for (program, text) in [
        (JEKYLL, "{::nomarkdown}HIDDEN{:/}"),
        (JEKYLL, "{::options toc_levels=\"1..2\" /}\n\nHIDDEN"),
        (JEKYLL, "{% raw %}\n```\n{% comment %}HIDDEN{% endcomment %}\n```\n{% endraw %}"),
        (JEKYLL, "$x_{{1}}$ HIDDEN"),
        (JEKYLL, "call (\"{:error}\") HIDDEN\n{: .loud}"),
        (VAULT, "`%%` HIDDEN"),
        (PLAIN, "```\n{% if false %}HIDDEN{% endif %}\n```\n\n`{% if x %}` y"),
    ] {
        assert_eq!(shown(program, &[], text), (true, Vec::new()), "{text}");
    }
}

#[test]
fn a_page_that_says_who_may_read_it_or_until_when_is_held_back() {
    for (program, says, by) in [
        (HUGO, "build:\n  render: never", "build.render"),
        (HUGO, "_build:\n  list: false", "_build.list"),
        (HUGO, "headless: true", "headless"),
        (HUGO, "expiryDate: 2021-01-01", "expiryDate"),
        (HUGO, "password: x", "password"),
        (HUGO, "params:\n  password: x", "params.password"),
        (JEKYLL, "password: x", "password"),
        (JEKYLL, "private: true", "private"),
        (HUGO, "unlisted: true", "unlisted"),
        (HEXO, "Password: 1", "password"),
        (ELEVENTY, "permalink: false", "permalink"),
    ] {
        let text = format!("---\n{says}\n---\nHIDDEN\n");
        assert_eq!(shown(program, &[], &text), (false, vec![by.to_owned()]), "{says}");
    }
    for says in ["build:\n  render: always\n  list: true", "headless: false", "password: \"\"", "expiryDate:"] {
        assert_eq!(shown(HUGO, &[], &format!("---\n{says}\n---\nHIDDEN\n")), (true, Vec::new()), "{says}");
    }
}
