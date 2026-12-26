use super::{carried, texts};

fn plain(html: &str) -> String {
    let (_, carried) = carried(&[(".obsidian/app.json", ""), ("b.md", html), ("a.png", "png")]);
    texts(&carried)["b.md"].to_owned()
}

#[test]
fn html_that_markdown_has_words_for_becomes_them() {
    for (html, markdown) in [
        ("a <b>loud </b>x, <em>soft</em> <span class=\"c\">y</span>\n", "a **loud** x, *soft* y\n"),
        ("<strong>Note:</strong>this <kbd>a_b &lt;</kbd>\n", "<strong>Note:</strong>this `a_b <`\n"),
        ("see <a href=\"/a b\" target=\"_blank\">it</a><a name=\"x\"></a>\n", "see [it](</a b>)\n"),
        ("x <img src=\"/a.png\" alt=\"a hill\" width=\"300\"/> y\n", "x ![a hill](a.png) y\n"),
        (
            "a\n<div align=\"center\">\n  <img src=\"/a.png\">\n  <p>one &amp; two_</p>three\n</div>\n",
            "a\n\n![](a.png)\n\none & two\\_\n\nthree\n",
        ),
        ("<h2 id=\"x\">Up <i>there</i></h2>\n\n**x**\n", "## Up *there*\n\n**x**\n"),
        ("<details>\n<summary>More</summary>\n\n*it*\n\n</details>\n", "**More**\n\n*it*\n\n\n"),
        ("<ul><li>a</li><li>b<ol><li>c</li></ol></li></ul>\n", "- a\n- b\n  1. c\n"),
        ("<blockquote><p>a</p><p>b<br>c</p></blockquote>\n", "> a\n>\n> b\\\n> c\n"),
        ("<pre><code class=\"language-rust\">a  &lt;\n\n`b`</code></pre>\n", "```rust\na  <\n\n`b`\n```\n"),
        (
            "<iframe width=\"5\" src=\"//www.youtube.com/embed/ab_c?rel=0\"></iframe>\n",
            "<https://www.youtube.com/embed/ab_c?rel=0>\n",
        ),
        (
            "x <iframe src=\"https://player.vimeo.com/video/12\">no</iframe>\n",
            "x <https://player.vimeo.com/video/12>\n",
        ),
        ("<video controls><source src=\"/v/a.mp4\"><source src=\"/v/a.ogg\">Sorry</video>\n", "[a.mp4](/v/a.mp4)\n"),
        (
            "H<sub>2</sub>O, 15<sup class=\"x\">th</sup> <q>so</q>\n",
            "H<sub>2</sub>O, 15<sup>th</sup> \u{201c}so\u{201d}\n",
        ),
        ("<p>H<sub>2</sub>O</p>\n", "H<sub>2</sub>O\n"),
        (
            "<b>(note)</b>word <b>(note)</b> <b>50%</b>x\n",
            "<strong>(note)</strong>word **(note)** <strong>50%</strong>x\n",
        ),
        ("<p><b>\u{300c}a\u{300d}</b>\u{3067} <b>b</b>.</p>\n", "<strong>\u{300c}a\u{300d}</strong>\u{3067} **b**.\n"),
        ("<b>a</b><b>c</b> <b><i>d</i></b>\n", "<strong>a</strong><strong>c</strong> ***d***\n"),
        ("<p><b>a</b><b>c</b></p>\n", "<strong>a</strong><strong>c</strong>\n"),
        ("<b>a <strong>b</strong></b>\n", "**a **b****\n"),
        ("<iframe data-src=\"https://a.test/x\"></iframe>\n", "<https://a.test/x>\n"),
        (
            "<img data-src=\"/a.png\" src=\"data:x\"><noscript><img src=\"/a.png\"></noscript>\n",
            "![](a.png)<noscript><img src=\"/a.png\"></noscript>\n",
        ),
        (
            "<img data-lazy><noscript><img src=\"/a.png\"></noscript>\n",
            "<img data-lazy><noscript><img src=\"/a.png\"></noscript>\n",
        ),
        ("<p>a<audio src=\"https://a.test/x\">b</p>\n", "a<https://a.test/x>b\n"),
        ("<a href=\"https://a.test/x\" title=\"so\">b</a>\n", "[b](https://a.test/x \"so\")\n"),
        ("a <a href=\"https://a.test/x\"></a><a href=\"#b\"></a>\n", "a <https://a.test/x>\n"),
        ("<p><a href=\"https://a.test/x\"><i class=\"icon\"></i>\n\nb\n", "<https://a.test/x>\n\nb\n"),
        ("<a href=\"https://a.test/x\"><p>b</p><p>c</p></a>\n", "[ b  c ](https://a.test/x)\n"),
        (
            "<div><a href=\"https://a.test/x\"><p>b</p><p>c</p></a></div>\n",
            "[b](https://a.test/x)\n\n[c](https://a.test/x)\n",
        ),
        (
            "<script src=\"https://a.test/a.js\"></script>\n\n<noscript>on</noscript>\n",
            "<script src=\"https://a.test/a.js\"></script>\n\n<noscript>on</noscript>\n",
        ),
        ("- a\n\n  <p>b</p>\n  <p>c</p>\n", "- a\n\n  b\n\n  c\n"),
        ("> <p>b</p>\n> <p>c</p>\n", "> b\n>\n> c\n"),
    ] {
        assert_eq!(plain(html), markdown, "{html}");
    }
}

#[test]
fn a_table_of_html_becomes_one_of_markdown() {
    let table = "<table><thead><tr><th>a</th><th>b|c</th></tr></thead>\n<tr><td colspan=2><p>d</p><p>e<br>f</p></td></tr></table>\n";
    assert_eq!(plain(table), "| a | b\\|c |\n|---|---|\n| d e<br>f |  |\n");
    assert_eq!(plain("<table><tr><td><img src=/a.png></td></tr></table>\n"), "![](a.png)\n");
    let tall = "<table><tr><td rowspan=\"2\">a</td><td>b</td></tr></table>\n";
    assert_eq!(plain(tall), tall, "a cell over two rows has no counterpart");
}

#[test]
fn html_without_a_counterpart_stays_as_written() {
    for html in [
        "<script>\nif (a < b) \"<p>x</p>\"\n</script>\n",
        "<svg><path d=\"M0\"/></svg>\n",
        "a Vec<String> b\n",
        "`<b>x</b>`\n\n    <p>x</p>\n",
        "<b>never closed\n",
        "<iframe srcdoc=\"a\"></iframe>\n",
        "<video poster=\"/a.png\"></video>\n",
        "<!-- a word -->\n",
    ] {
        assert_eq!(plain(html), html);
    }
    assert_eq!(plain("<p>a</p><script>b\n"), "a\n\n<script>b\n");
    let link = "<a href=\"https://a.test/x\">";
    assert_eq!(plain(&format!("{link}<div></div>\n\nb\n")), format!("{link} \n\nb\n"), "the build tells of it");
    assert_eq!(plain("<Box>\n<p>in</p>\n</Box>\n"), "<Box>\n\nin\n\n</Box>\n", "words in what is not known are kept");
}

#[test]
fn no_text_becomes_out_of_all_proportion() {
    let of = |before: &str, piece: &str, after: &str| {
        let count = 50_000 / (piece.len() + before.len() + after.len());
        [before.repeat(count), piece.repeat(count), after.repeat(count), "\n".to_owned()].concat()
    };
    let mut texts: Vec<String> = Vec::new();
    for piece in
        ["<b>a<p>", "<b>", "<p>", "<blockquote>a", "<ul><li>a", "<td colspan=32>", "<tr><td colspan=32>", "<iframe>"]
    {
        texts.extend([of("", piece, ""), of("<b>", piece, ""), of("<div>", piece, ""), of("", piece, "</iframe>")]);
    }
    // Marks: with no end, each of another name, with an end, and with what looks like code across that.
    let named = (0..5_000).map(|n| ["{{< n", &n.to_string(), " >}}"].concat()).collect();
    let shut = |inside: &str| of("", &format!("{{{{< note >}}}}{inside}{{{{< /note >}}}}\n"), "");
    texts.extend([of("", "{{< note >}}", ""), of("", "{{< ", ""), named, shut("a"), shut("\n```\n")]);
    for text in texts {
        let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", &text)]);
        let made: usize = carried.files.values().map(|bytes| bytes.len()).sum();
        let start: String = text.chars().take(40).collect();
        assert!(made <= 64 * text.len() + 4096, "{start}: {} bytes became {made}", text.len());
    }
}

#[test]
fn a_picture_that_is_in_the_page_itself_leaves_its_words() {
    let page = concat!(
        "a <img src=\"data:image/png;base64,iVBO\" alt=\"a red bike\"> b\n\n",
        "<p><img src='data:image/svg+xml,<svg a=\"b\">' alt=\"a blue bike\"></p>\n\n",
        "<div><img src=\"data:image/gif;base64,R0\"></div>\n",
    );
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", page)]);
    let expected = "a ![a red bike](data:image/png) b\n\n![a blue bike](data:image/svg+xml)\n\n<img src=\"data:image/gif;base64,R0\">\n";
    assert_eq!(texts(&carried)["a.md"], expected);
}

#[test]
fn a_mark_ends_with_its_text_and_begins_at_a_word() {
    for (html, markdown) in [
        ("a<b> x</b> c\n", "a **x** c\n"),
        ("a <b>b\n\nc</b> d\n", "a <b>b\n\nc d\n"),
        ("- <p>b</p>\n- c\n", "- b\n  \n- c\n"),
        ("a <video><span>b</span></video> c\n", "a <video><span>b</span></video> c\n"),
    ] {
        assert_eq!(plain(html), markdown);
    }
}
