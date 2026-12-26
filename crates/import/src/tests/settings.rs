use super::{carried, left, texts};
use crate::{Carried, Engine};

/// One text of a folder with these files.
fn text(files: &[(&str, &str)], to: &str) -> String {
    let (_, carried) = carried(files);
    texts(&carried).get(to).map_or_else(|| panic!("{to} is not in {:?}", texts(&carried)), |text| (*text).to_owned())
}

#[test]
fn the_folders_of_a_site_are_the_ones_its_settings_name() {
    const LINK: &str = "---\ntitle: A\n---\n![b](/b.png)\n";
    const MADE: &str = "---\ntitle: A\n---\n\n![b](b.png)\n";
    let hugo = ("hugo.yaml", "contentDir: ./words/\nstaticDir: [files, more]\n");
    assert_eq!(text(&[hugo, ("words/a.md", LINK), ("more/b.png", "png")], "a.md"), MADE);
    let hexo = ("_config.yml", "source_dir: words\n");
    let post = ("words/_posts/x.md", "x\n");
    assert_eq!(text(&[hexo, post, ("words/a.md", LINK), ("words/b.png", "png")], "a.md"), MADE);
    let jekyll = ("_config.yml", "source: docs\ncollections_dir: all\n");
    let files = [jekyll, ("docs/a.md", LINK), ("docs/b.png", "png"), ("docs/all/_posts/2024-01-01-x.md", "x\n")];
    assert_eq!(text(&files, "a.md"), MADE.replace("A\n-", "A\naliases:\n- /a.html\n-"));
    assert_eq!(text(&files, "2024-01-01-x.md"), "---\naliases:\n- /2024/01/01/x.html\n---\n\nx\n");
    let astro =
        ("src/content.config.ts", "const a = glob({ pattern: '*', base: './src/words' });\nglob({ base: \"posts\" })");
    let files =
        [("astro.config.ts", ""), astro, ("src/words/a.md", LINK), ("posts/b.md", LINK), ("README.md", "# A\n")];
    assert_eq!(text(&files, "words/a.md"), LINK.replace("---\n!", "---\n\n!"));
    assert_eq!(left(&carried(&files).1), ["README.md", "astro.config.ts", "src/content.config.ts"]);
}

#[test]
fn hugo_reads_a_folder_of_settings_before_the_file_at_the_root() {
    let files = [
        ("hugo.json", "{\"title\": \"root\", \"params\": {\"author\": \"Wren\", \"description\": \"root\"}}"),
        ("config/_default/hugo.yaml", "title: folder\nbaseURL: https://wren.test/\n"),
        ("config/_default/params.json", "{\"description\": \"folder\"}"),
        ("config/_default/languages.zh-cn.toml", "contentDir = \"content/zh\"\ntitle = \"two\"\n"),
        ("config/_default/languages.toml", "[en]\ntitle = \"first\"\n"),
        ("config/production/config.toml", "timeZone = \"Europe/Rome\"\n"),
        ("content/a.md", "x\n"),
        ("content/zh/a.md", "y\n"),
    ];
    let (_, carried) = carried(&files);
    let texts = texts(&carried);
    let own = "title = \"first\"\ndescription = \"folder\"\nauthor = \"Wren\"\ntimezone = \"Europe/Rome\"\n";
    assert_eq!(texts["_ink.toml"], format!("{own}aliases = [\"/index.xml\"]\n"));
    assert_eq!((texts["a.md"], texts["zh-cn/a.md"]), ("x\n", "y\n"));
    assert_eq!(carried.settings, ["languages.zh-cn.title"], "ink has one title for a site");
}

#[test]
fn what_is_given_and_not_used_is_named() {
    let config = "title: Gears\ntagline: of wood\ndescription: gears\nauthor: {name: Wren, email: a@wren.test}\n";
    let page = concat!(
        "---\nseries: [One, Two]\nimage: https://else.test/a.png\nTOC: no\ntags: [no, Y]\nseen: 2024-02-02\n",
        "categories: Hills\n---\nx\n",
    );
    let (_, carried) = carried(&[("_config.yml", config), ("_posts/2024-01-01-a.md", page)]);
    assert_eq!(carried.settings, ["author.email", "tagline"]);
    assert_eq!(carried.keys.keys().collect::<Vec<_>>(), ["image", "seen", "series"]);
    let post = texts(&carried)["2024-01-01-a.md"];
    let front =
        "contents: false\nseries: One\ntags:\n- Hills\n- \"no\"\n- \"Y\"\naliases:\n- /hills/2024/01/01/a.html\n";
    assert!(post.contains(front), "{post}");
}

#[test]
fn the_only_picture_a_text_names_is_the_one_for_it() {
    let picture = |front: &str| {
        let page = format!("---\n{front}---\nx\n");
        let files = [("hugo.toml", ""), ("content/a.md", &*page), ("static/a.png", "png"), ("static/b.png", "png")];
        text(&files, "a.md").lines().find_map(|line| line.strip_prefix("image: ")).map(str::to_owned)
    };
    assert_eq!(picture("cover: {image: /a.png, alt: a hill}\n").as_deref(), Some("a.png"));
    assert_eq!(picture("small: /a.png\nlarge: /b.png\n"), None, "one of two is a guess");
    assert_eq!(picture("icon: /a.png\nimages: [/b.png]\n").as_deref(), Some("b.png"));
}

#[test]
fn a_line_ends_as_it_did_with_the_program_that_read_it() {
    let hexo = |files: &[(&str, &str)]| {
        text(&[&[("_config.yml", "title: a\n"), ("source/_posts/a.md", "x\ny\n")], files].concat(), "a.md")
            .contains("x\\\ny")
    };
    assert!(hexo(&[]) && hexo(&[("package.json", "{\"dependencies\": {\"hexo\": \"7\"}}")]));
    assert!(!hexo(&[("package.json", "{\"dependencies\": {\"hexo-renderer-pandoc\": \"1\"}}")]));
}

#[test]
fn the_language_of_a_site_is_the_one_it_names_first() {
    let own = |config| text(&[("hugo.toml", config), ("content/a.md", "x\n")], "_ink.toml");
    assert_eq!(own("defaultContentLanguage = \"fr\"\n"), "lang = \"fr\"\naliases = [\"/index.xml\"]\n");
    assert_eq!(
        own("defaultContentLanguage = \"fr\"\nlanguageCode = \"fr-ch\"\n"),
        "lang = \"fr-ch\"\naliases = [\"/index.xml\"]\n"
    );
}

#[test]
fn a_yes_is_one_however_it_is_typed() {
    for (yes, contents) in [("yes", "true"), ("\"on\"", "true"), ("\"off\"", "false"), ("maybe", "")] {
        let page = format!("---\ntoc: {yes}\n---\nx\n");
        let own = text(&[("hugo.toml", ""), ("content/a.md", &page)], "a.md");
        assert_eq!(own.contains(&format!("contents: {contents}\n")), !contents.is_empty(), "{own}");
    }
}

#[test]
fn a_page_found_by_its_name_is_the_only_one_with_it() {
    let post = "---\naliases: [../c, d/]\n---\n[a]({{< ref \"ridge\" >}}) [b]({{< ref \"lake\" >}})\n";
    let files = [
        ("hugo.toml", ""),
        ("content/walks/now.md", post),
        ("content/a/ridge.md", "x\n"),
        ("content/b/c/ridge.md", "x\n"),
        ("content/b/lake.md", "x\n"),
        ("content/b/lake.png", "png"),
    ];
    let text = text(&files, "walks/now.md");
    assert_eq!(text, "---\naliases:\n- /c\n- /walks/d/\n---\n\n[a](ridge) [b](/b/lake.md)\n");
}

#[test]
fn the_folder_of_one_program_is_not_taken_for_that_of_another() {
    let page = "---\npermalink: /old/\n---\nx\n";
    let (engine, Carried { files, .. }) = carried(&[("eleventy.config.js", ""), ("_posts/2024-01-02-a.md", page)]);
    assert_eq!((engine, files.len()), (Engine::Eleventy, 1));
    let (engine, _) = carried(&[("config.yml", "a: 1\n"), ("static/a.png", "png"), ("a.md", "x\n")]);
    assert_eq!(engine, Engine::Markdown, "nothing is written where Hugo looks for it");
}

#[test]
fn a_day_in_a_name_is_one_with_either_sign_after_it() {
    let config = ("config.toml", "base_url = \"https://wren.test\"\n");
    let made =
        text(&[config, ("content/a/2024-01-02_lake.md", "+++\ntitle = \"A\"\n+++\nx\n")], "a/2024-01-02-lake.md");
    assert_eq!(made, "---\ntitle: A\n---\n\nx\n", "its address is the one it had");
}

#[test]
fn a_day_that_can_be_read_in_two_ways_is_none_and_nobody_sees_the_writing() {
    for (written, own) in [
        ("01/02/2024", None),
        ("31/12/2024", None),
        ("3.4.2024", None),
        ("Jan 2, 24", None),
        ("soon", None),
        ("2 March 2024", Some("2024-03-02")),
        ("2024/3/2 10:00", Some("2024-03-02")),
        ("March 2, 2024", Some("2024-03-02")),
    ] {
        let page = format!("---\ndate: {written}\nmood: calm\n---\nhi\n");
        let (_, carried) = carried(&[("hugo.toml", ""), ("content/posts/a.md", &page)]);
        let draft = if own.is_none() { "draft: true\n" } else { "" };
        let day = own.unwrap_or(written);
        assert_eq!(texts(&carried)["posts/a.md"].replace('"', ""), format!("---\ndate: {day}\n{draft}---\n\nhi\n"));
        assert_eq!(carried.doubted.keys().collect::<Vec<_>>(), if own.is_none() { vec![written] } else { Vec::new() });
        assert_eq!(carried.keys.into_keys().collect::<Vec<_>>(), ["mood"]);
    }
}
