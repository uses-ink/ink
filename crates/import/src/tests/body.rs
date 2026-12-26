use super::{carried, texts};

#[test]
fn lines_that_ended_on_the_page_still_do() {
    let poem = "Teeth of brass  \nturn, \nand turn\n\n> [!NOTE]\n> a\n> b\n\n![](a.png)\n![](b.png)\n\n![](a.png)\nunder\n\nTwo\nlines\n---\n\n- c\n  d\n\n```\nx\ny\n```\n";
    let kept = "Teeth of brass  \nturn,\\\nand turn\n\n> [!NOTE]\n> a\\\n> b\n\n![](a.png)\n![](b.png)\n\n![](a.png)\nunder\n\nTwo\nlines\n---\n\n- c\\\n  d\n\n```\nx\ny\n```\n";
    let hexo = |settings: &str| {
        let (_, carried) = carried(&[("_config.yml", settings), ("source/_posts/a.md", poem)]);
        texts(&carried)["a.md"].to_owned()
    };
    assert_eq!(hexo("title: a\n"), kept);
    assert_eq!(hexo("marked:\n  breaks: false\n"), poem);
    let hugo = |settings| {
        let (_, carried) = carried(&[("hugo.toml", settings), ("content/a.md", poem)]);
        texts(&carried)["a.md"].to_owned()
    };
    assert_eq!(hugo(""), poem);
    assert_eq!(hugo("[markup.goldmark.renderer]\nhardWraps = true\n"), kept);
}

#[test]
fn headings_that_are_all_deep_are_lifted_together() {
    let own = |text: &str| {
        let (_, carried) = carried(&[("content/a.md", text)]);
        texts(&carried)["a.md"].to_owned()
    };
    assert_eq!(own("#### a\n\n> ##### b\n\n```\n#### c\n```\n"), "## a\n\n> ### b\n\n```\n#### c\n```\n");
    assert_eq!(own("# t\n\n### a\n"), "# t\n\n## a\n");
    for kept in ["## a\n\n#### b\n", "### a\n\nb\n---\n", "# a\n\n# b\n\n### c\n"] {
        assert_eq!(own(kept), kept);
    }
}
