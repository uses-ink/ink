use super::{carried, texts};

/// The text a page of Hugo has, whether it is a draft, and what is doubted of it.
fn page(text: &str) -> (String, bool, Vec<String>) {
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", text)]);
    let made = texts(&carried)["a.md"];
    let doubted = carried.doubted.keys().cloned().collect();
    (made.trim_start_matches("---\ndraft: true\n---\n\n").to_owned(), made.starts_with("---\ndraft: true\n"), doubted)
}

#[test]
fn words_in_what_no_manual_knows_are_for_nobody_yet() {
    for text in [
        "{{< encryptor \"hunter2\" \"ask me\" >}}\nvery private\n{{< /encryptor >}}\n",
        "{{% encryptor pass=\"hunter2\" %}}very private{{% /encryptor %}}\n",
        "a {{< encryptor it's hunter2 >}}very private{{</ encryptor >}} b\n",
        "{{< encryptor >}}\n{{< encryptor >}}\nvery private\n{{< /encryptor >}}\n",
        "{{< x {{< /encryptor >}}\n",
    ] {
        assert_eq!(page(text), (text.to_owned(), true, vec!["encryptor".to_owned()]));
    }
    let alone = "{{< deck \"hunter2\" />}}\n";
    assert_eq!(page(alone), (alone.to_owned(), true, vec!["deck".to_owned()]));
    let nameless = "{{< \"hunter2\" >}}\n";
    assert_eq!(page(nameless), (nameless.to_owned(), true, vec!["{{< >}}".to_owned()]));
    let code = "```\n{{< encryptor >}}a{{< /encryptor >}}\n```\n";
    assert_eq!(page(code), (code.to_owned(), false, Vec::new()));
}

#[test]
fn a_condition_ink_cannot_ask_holds_its_words_back() {
    for (step, name) in [
        ("{% if(page.x) %}a{% endif %}\n", "if"),
        ("{%- ifchanged -%}a{%- endifchanged -%}\n", "ifchanged"),
        ("{% for a in b %}a{% endfor %}\n", "for"),
    ] {
        let (_, carried) = carried(&[("_config.yml", ""), ("a.md", &format!("---\n---\n{step}"))]);
        assert_eq!(texts(&carried)["a.md"], format!("---\ndraft: true\naliases:\n- /a.html\n---\n\n{step}"));
        assert_eq!(carried.doubted.into_keys().collect::<Vec<_>>(), [name]);
        assert_eq!(carried.drafts.len(), 0);
    }
}

#[test]
fn a_shortcode_of_zola_ends_whatever_is_open() {
    let text = "{{ deck(n=1) }}\n{% box(title=\"Look\") %}\n{% inner() %}\nx\n{% end %}\ny\n{% end %}\n";
    let config = ("config.toml", "base_url = \"https://wren.test\"\n");
    let (_, carried) = carried(&[config, ("content/a.md", text)]);
    assert_eq!(texts(&carried)["a.md"], format!("---\ndraft: true\n---\n\n{text}"));
    assert_eq!(carried.doubted.into_keys().collect::<Vec<_>>(), ["box", "deck"]);
}

#[test]
fn what_hugo_shows_around_words_and_pictures_is_kept() {
    let text = concat!(
        "{{< details summary=\"More *here*\" >}}\n- a\n\n{{< details >}}b{{< /details >}}\n{{< /details >}}\n\nc\n\n",
        "{{< comment >}}later{{< /comment >}}\n\n",
        "{{< figure src=\"a.png\" title=\"Mill\" caption=\"By the river.\" attr=\"Ann Lee\" attrlink=\"https://wren.test\" >}}\n",
    );
    let (made, draft, doubted) = page(text);
    let lines: Vec<&str> =
        made.split("\n\n").map(|part| part.trim_matches('\n')).filter(|part| !part.is_empty()).collect();
    assert_eq!(
        lines.join("\n\n") + "\n",
        concat!(
            "**More *here***\n\n- a\n\n**Details**\n\nb\n\nc\n\n",
            "![](a.png)\n\n*Mill*\n\n*By the river. [Ann Lee](https://wren.test)*\n",
        )
    );
    assert!(!draft && doubted.is_empty());
}

#[test]
fn a_quote_of_hexo_says_whose_it_is_and_a_block_of_code_what_it_is_called() {
    let text = concat!(
        "{% blockquote Ann O'Brien, Letters %}\none\n\ntwo\n{% endblockquote %}\n\n",
        "{% quote Wren, Ann https://wren.test/a The mill %}three{% endquote %}\n\n",
        "- a\n\n  {% pullquote left %}\n  b\n  {% endpullquote %}\n\n{% codeblock Array.map lang:js line_number:false https://wren.test/map Map %}\nx\n{% endcodeblock %}\n",
    );
    let (_, carried) = carried(&[("_config.yml", "source_dir: source\n"), ("source/_posts/a.md", text)]);
    let made = texts(&carried)["a.md"];
    assert_eq!(
        made,
        concat!(
            "> one\n>\n> two\n>\n> **Ann O'Brien** Letters\n\n",
            "> three\n>\n> **Wren, Ann** [The mill](https://wren.test/a)\n\n",
            "- a\n\n  > b\n\n**Array.map** [Map](https://wren.test/map)\n\n```js\nx\n```\n",
        )
    );
    assert_eq!((carried.plainer, carried.doubted.len()), (1, 0));
}

#[test]
fn quotes_are_in_one_another_only_so_deep_and_what_is_deeper_is_held_back() {
    let own = |deep: usize| {
        let text = "{% quote %}\n".repeat(deep)
            + "{% codeblock mark:1 %}\nx\n{% endcodeblock %}\n"
            + &"{% endquote %}\n".repeat(deep);
        let (_, carried) = carried(&[("_config.yml", "source_dir: source\n"), ("source/_posts/a.md", &text)]);
        (texts(&carried)["a.md"].to_owned(), carried.plainer, carried.doubted.into_keys().collect::<Vec<_>>())
    };
    assert_eq!(own(4), ("> > > > ```\n> > > > x\n> > > > ```\n".to_owned(), 1, Vec::new()));
    let (text, _, doubted) = own(5);
    assert!(text.contains("> > > > {% quote %}"), "{text}");
    assert_eq!(doubted, ["quote"]);
}

#[test]
fn a_name_may_have_a_dash_or_a_line_in_it() {
    assert_eq!(page("{{< figure data-a_b=1 src=\"a.png\" >}}\n").0, "![](a.png)\n");
    assert_eq!(page("{{< my-own_box it's >}}\n").2, ["my-own_box"]);
}

#[test]
fn a_film_is_a_link_to_its_page_by_the_title_it_has() {
    let page =
        "{{< youtube a1 >}}\n\n{{< youtube id=\"a1\" title=\"The canal\" >}}\n\n{{< vimeo id=2 title=\"Gears\" >}}\n";
    let (_, carried) = carried(&[("hugo.toml", ""), ("content/a.md", page)]);
    let expected = concat!(
        "<https://www.youtube.com/watch?v=a1>\n\n[The canal](https://www.youtube.com/watch?v=a1)\n\n",
        "[Gears](https://vimeo.com/2)\n",
    );
    assert_eq!(texts(&carried)["a.md"], expected);
}
