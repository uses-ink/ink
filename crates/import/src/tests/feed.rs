use super::{carried, left};

/// Where the feed was, for a folder with these files.
fn feeds(files: &[(&str, &str)]) -> Vec<String> {
    carried(files).1.feeds.iter().map(ToString::to_string).collect()
}

#[test]
fn the_feed_keeps_the_address_each_program_gave_it() {
    const POST: &str = "---\ndate: 2024-01-02\n---\nx\n";
    let hugo = |settings| feeds(&[("hugo.toml", settings), ("content/a.md", POST)]);
    assert_eq!(hugo(""), ["/index.xml"]);
    assert_eq!(hugo("[outputFormats.RSS]\nbaseName = \"feed\"\n"), Vec::<String>::new(), "it is where it was");
    let zola = |settings: &str| {
        feeds(&[("config.toml", &format!("base_url = \"https://wren.test\"\n{settings}")), ("content/a.md", "x")])
    };
    assert_eq!(zola(""), Vec::<String>::new());
    assert_eq!(zola("generate_feeds = true\n"), ["/atom.xml"]);
    assert_eq!(
        zola("generate_feeds = true\nfeed_filenames = [\"rss.xml\", \"news/atom.xml\"]\n"),
        ["/rss.xml", "/news/atom.xml"]
    );
    let hexo = |settings| feeds(&[("_config.yml", settings), ("source/_posts/a.md", POST)]);
    assert_eq!(hexo("title: a\n"), ["/atom.xml"]);
    assert_eq!(hexo("feed:\n  type: [atom, rss2]\n  path: [atom.xml, rss2.xml]\n"), ["/atom.xml", "/rss2.xml"]);
    let jekyll = |settings| feeds(&[("_config.yml", settings), ("_posts/2024-01-02-a.md", POST)]);
    assert_eq!(jekyll("title: a\n"), Vec::<String>::new());
    assert_eq!(jekyll("feed:\n  path: /blog/feed.xml\n"), ["/blog/feed.xml"]);
}

#[test]
fn a_file_that_makes_a_feed_says_where_it_was_and_stays_behind() {
    let liquid = "---\npermalink: /news/atom.xml\n---\n<feed>{% for post in site.posts %}\n";
    let files =
        [("_config.yml", ""), ("_posts/2024-01-02-a.md", "x\n"), ("atom.xml", liquid), ("_includes/rss.xml", liquid)];
    let (_, jekyll) = carried(&files);
    assert_eq!(jekyll.feeds.iter().map(ToString::to_string).collect::<Vec<_>>(), ["/news/atom.xml"]);
    assert_eq!(left(&jekyll), ["_includes/rss.xml", "atom.xml"]);
    let astro = [
        ("astro.config.mjs", ""),
        ("src/content/blog/a.md", "x\n"),
        ("src/pages/rss.xml.js", "import rss from '@astrojs/rss';"),
        ("src/pages/[lang]/rss.xml.js", "import rss from '@astrojs/rss';"),
        ("src/pages/atom.xml.js", "// none"),
    ];
    let (_, made) = carried(&astro);
    assert_eq!(made.feeds.iter().map(ToString::to_string).collect::<Vec<_>>(), ["/rss.xml"]);
    assert_eq!(made.makers.iter().map(model::Path::as_str).collect::<Vec<_>>(), ["src/pages/atom.xml.js"]);
    let eleventy =
        [("eleventy.config.js", ""), ("src/a.md", "x\n"), ("src/feed.njk", liquid), ("src/rss.njk", "<rss>{{ x }}")];
    assert_eq!(feeds(&eleventy), ["/news/atom.xml"]);
}

#[test]
fn the_settings_name_the_address_the_feed_had() {
    let (_, carried) = carried(&[("hugo.toml", "title = \"Wren\"\n"), ("content/a.md", "x\n")]);
    let settings = super::texts(&carried)["_ink.toml"].to_owned();
    assert_eq!(settings, "title = \"Wren\"\naliases = [\"/index.xml\"]\n");
}
