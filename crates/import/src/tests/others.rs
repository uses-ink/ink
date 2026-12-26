use super::{carried, left, texts};
use crate::Engine;

#[test]
fn a_site_of_zola_becomes_a_folder() {
    let (engine, carried) = carried(&[
        ("config.toml", "base_url = \"https://wren.test/blog\"\ntitle = \"Gears\"\ndefault_language = \"fr\"\n"),
        ("content/_index.md", "+++\nsort_by = \"date\"\n+++\n"),
        ("content/posts/_index.md", "+++\ntitle = \"Posts\"\npaginate_by = 5\n+++\n"),
        (
            "content/posts/2024-01-02-lake/index.md",
            "+++\ntitle = \"Lake\"\ndate = 2024-01-03\n[taxonomies]\ntags = [\"cold water\"]\n[extra]\nmood = 1\nimage = \"a.png\"\n+++\n[r](@/posts/ridge.md#up) ![a](a.png) {{ youtube(id=\"ab_c\", autoplay=true) }} {{ figure(src=\"a.png\", caption=\"so\") }}\n",
        ),
        ("content/posts/2024-01-02-lake/a.png", "png"),
        (
            "content/posts/ridge.md",
            "+++\ndate = 2024-05-06\npath = \"old/ridge\"\n+++\n[l](https://wren.test/blog/posts/lake/) [m](/blog/posts/lake/)\n",
        ),
        ("templates/x.html", "x"),
    ]);
    assert_eq!(engine, Engine::Zola);
    let texts = texts(&carried);
    assert_eq!(texts["_ink.toml"], "title = \"Gears\"\nlang = \"fr\"\n");
    let lake = texts["posts/2024-01-02-lake.md"];
    assert!(lake.contains("- cold water\n") && lake.contains("image: /posts/2024-01-02-lake/a.png"), "{lake}");
    let picture = "/posts/2024-01-02-lake/a.png";
    let end = format!(
        "[r](ridge.md#up) ![a]({picture}) <https://www.youtube.com/watch?v=ab_c> {{{{ figure(src=\"a.png\", caption=\"so\") }}}}\n"
    );
    assert!(lake.ends_with(&end), "{lake}");
    let ridge = texts["posts/ridge.md"];
    assert!(ridge.contains("- /old/ridge/\n"), "{ridge}");
    assert!(ridge.ends_with("[l](2024-01-02-lake.md) [m](2024-01-02-lake.md)\n"), "{ridge}");
    assert_eq!(left(&carried), ["templates/x.html"]);
    assert_eq!(carried.keys.keys().collect::<Vec<_>>(), ["extra.mood", "paginate_by", "sort_by"]);
}

#[test]
fn a_site_of_hexo_becomes_a_folder() {
    let (engine, carried) = carried(&[
        ("_config.yml", "title: Gears\nlanguage: zh-CN\nurl: https://wren.test\npermalink: :year/:month/:title/\n"),
        (
            "source/_posts/hills/Ridge One.md",
            "---\ntitle: Ridge\ndate: 2024-05-06 07:08:09\ncategories:\n  - [Hills, North]\n---\n{% asset_img a.png 300 a hill %} {% post_link lake \"the lake\" %} ![](/img/b.png)\n{% codeblock lang:js %}\nx\n{% endcodeblock %}\n",
        ),
        ("source/_posts/hills/Ridge One/a.png", "png"),
        ("source/_posts/lake.md", "---\ndate: 2024/1/2 10:00\n---\nx\n"),
        ("source/_drafts/later.md", "y\n"),
        ("source/about/index.md", "---\ntitle: About\ndate: 2020-01-01\n---\nme\n"),
        ("source/tags/index.md", "---\ntype: tags\n---\n"),
        ("source/img/b.png", "png"),
        ("themes/x/README.md", "# Theme\n"),
        ("README.md", "# Repo\n"),
    ]);
    assert_eq!(engine, Engine::Hexo);
    let texts = texts(&carried);
    assert_eq!(texts["_ink.toml"], "title = \"Gears\"\nlang = \"zh-CN\"\naliases = [\"/atom.xml\"]\n");
    let ridge = texts["hills/Ridge One.md"];
    assert!(ridge.contains("- /2024/05/hills/Ridge One/\n"), "{ridge}");
    assert!(
        ridge.ends_with("![a hill](/hills/Ridge%20One/a.png) [the lake](/lake.md) ![](/img/b.png)\n```js\nx\n```\n"),
        "{ridge}"
    );
    assert!(texts["lake.md"].contains("2024-01-02"), "{}", texts["lake.md"]);
    assert!(texts["later.md"].contains("draft: true"));
    assert_eq!(texts["about.md"], "---\ntitle: About\n---\n\nme\n");
    assert_eq!(left(&carried), ["README.md", "source/tags/index.md", "themes/x/README.md"]);
}

#[test]
fn a_site_of_astro_becomes_a_folder() {
    let (engine, carried) = carried(&[
        ("astro.config.mjs", "export default {}"),
        (
            "src/content/blog/lake.md",
            "---\ntitle: Lake\npubDate: Jul 08 2022\nheroImage: ../../assets/a.png\n---\n![a](@/assets/a.png) [r](/blog/ridge)\n",
        ),
        ("src/content/blog/ridge/index.md", "---\npubDatetime: 2022-09-23T15:22:00Z\n---\nx\n"),
        ("src/assets/a.png", "png"),
        ("src/pages/index.astro", "x"),
        ("public/b.png", "png"),
        ("README.md", "# Repo\n"),
    ]);
    assert_eq!(engine, Engine::Astro);
    let texts = texts(&carried);
    let lake = texts["blog/lake.md"];
    assert!(lake.contains("2022-07-08") && lake.contains("image: /assets/a.png"), "{lake}");
    assert!(lake.ends_with("![a](/assets/a.png) [r](ridge.md)\n"), "{lake}");
    assert!(texts.contains_key("blog/ridge.md") && texts.contains_key("b.png"));
    assert_eq!(left(&carried), ["README.md", "astro.config.mjs", "src/pages/index.astro"]);
}

#[test]
fn a_site_of_eleventy_becomes_a_folder() {
    let (engine, carried) = carried(&[
        (".eleventy.js", "x"),
        ("README.md", "# Repo\n"),
        ("src/index.md", "---\nlayout: x\n---\nhi\n"),
        ("src/posts/lake.md", "---\ndate: 2024-01-02\npermalink: /old/lake/\n---\n![a](/img/a.png)\n"),
        ("src/_includes/x.md", "x\n"),
        ("src/img/a.png", "png"),
    ]);
    assert_eq!(engine, Engine::Eleventy);
    let texts = texts(&carried);
    assert_eq!(texts["index.md"], "hi\n");
    let lake = texts["posts/lake.md"];
    assert!(lake.contains("- /old/lake/\n") && lake.ends_with("![a](/img/a.png)\n"), "{lake}");
    assert_eq!(left(&carried), ["README.md", "src/_includes/x.md"]);
}

#[test]
fn a_page_of_a_list_is_left_behind_and_a_name_that_begins_low_is_not() {
    let (_, carried) = carried(&[
        ("hugo.toml", "baseURL = \"https://wren.test/\"\n"),
        ("content/tags/hills/_index.md", "---\ntitle: Hills\n---\n"),
        ("content/search.md", "---\nlayout: search\n---\n"),
        ("content/_walks/_index.md", "---\ntitle: Walks\n---\n"),
        ("content/_walks/a.md", "---\ndate: 2024-01-01\ndate: 2024-01-02\nimage: https://else.test/a.png\n---\nx\n"),
        ("content/_walks/b.md", "---\nimage: /a.svg\n---\nx\n"),
        ("static/a.svg", "<svg/>"),
    ]);
    let texts = texts(&carried);
    assert!(texts.contains_key("walks/_index.md"), "{texts:?}");
    assert_eq!(texts["walks/a.md"], "---\ndate: \"2024-01-02\"\n---\n\nx\n", "the last of two counts");
    assert_eq!(texts["walks/b.md"], "x\n", "no preview shows an svg");
    assert_eq!(left(&carried), ["content/search.md", "content/tags/hills/_index.md"]);
}

#[test]
fn a_tab_is_a_blank_to_hexo() {
    let (engine, carried) =
        carried(&[("_config.yml", "title: Gears\n"), ("source/_posts/a.md", "---\ntags:\n\t- walks\n---\nhi\n")]);
    assert_eq!(engine, Engine::Hexo);
    assert!(texts(&carried).values().any(|text| text.contains("- walks")), "{:?}", texts(&carried));
}

#[test]
fn posts_in_a_folder_of_a_repository_are_no_secret() {
    let (_, carried) =
        carried(&[("README.md", "# Tool\n"), ("blog/source/_posts/a.md", "---\ndate: 2024-01-01\n---\nhi\n")]);
    assert!(texts(&carried).contains_key("blog/source/posts/a.md"), "{:?}", texts(&carried));
}

/// The aliases a file has, from a folder with these files.
fn aliases(files: &[(&str, &str)], to: &str) -> Vec<String> {
    let (_, carried) = carried(files);
    let texts = texts(&carried);
    let front = texts[to].split("---").nth(1).unwrap_or_default().to_owned();
    front.lines().filter_map(|line| line.strip_prefix("- ")).map(str::to_owned).collect()
}

#[test]
fn an_old_address_is_spelled_as_its_program_did() {
    const POST: &str = "---\ntitle: One\ndate: 2024-01-02\nabbrlink: 47700\n---\nx\n";
    let hugo = |settings| ("config.toml", settings);
    assert_eq!(aliases(&[hugo(""), ("content/posts/0.1_A  b.md", POST)], "posts/0.1_A  b.md"), ["/posts/0.1_a-b/"]);
    assert_eq!(
        aliases(
            &[
                hugo("title = 'a'\n"),
                ("config/_default/config.toml", "title = 'b'\n[permalinks]\nposts = '/:section/:slugorfilename/'\n"),
                ("content/posts/in/It_is.md", POST)
            ],
            "posts/in/It_is.md"
        ),
        ["/posts/it_is/"]
    );
    let jekyll = ("_config.yml", "permalink: /p/:title\n");
    assert_eq!(
        aliases(&[jekyll, ("_posts/2024-01-02-UE5_Is it.md", POST)], "2024-01-02-UE5_Is it.md"),
        ["/p/UE5_Is-it"]
    );
    let hexo = |settings| ("_config.yml", settings);
    let post = "source/_posts/Lake/2024-01-02-Big_One.md";
    let to = "Lake/2024-01-02-Big_One.md";
    assert_eq!(aliases(&[hexo("title: a\n"), (post, POST)], to), ["/2024/01/02/Lake/2024-01-02-Big_One/"]);
    let named = "permalink: news/:title/\nnew_post_name: :year-:month-:day-:title.md\n";
    assert_eq!(aliases(&[hexo(named), (post, POST)], to), ["/news/Lake/Big_One/"]);
    assert_eq!(aliases(&[hexo("permalink: posts/:abbrlink.html\n"), (post, POST)], to), ["/posts/47700.html"]);
    for settings in ["astro.config.mjs", "eleventy.config.js"] {
        let folder = if settings.starts_with("astro") {
            "src/content/posts/2024-01-02-x_y.md"
        } else {
            "src/posts/2024-01-02-x_y.md"
        };
        assert_eq!(aliases(&[(settings, ""), (folder, POST)], "posts/2024-01-02-x_y.md"), ["/posts/2024-01-02-x_y/"]);
    }
    let made = "---\ntitle: One\npermalink: '/a/{{ title }}/'\n---\nx\n";
    assert_eq!(aliases(&[("eleventy.config.js", ""), ("src/one.md", made)], "one.md"), Vec::<String>::new());
}
