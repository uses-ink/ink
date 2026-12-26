mod formula;

use proptest::prelude::*;
use proptest::sample::select;

use crate::case::Case;
use formula::formula;

/// Random folders, built from the shapes writers send: dated posts, pages, sections, readmes, settings,
/// pictures, broken names; markdown that links among them, to missing files and to the web.
pub struct Folders;

/// One file of a random folder, as a writer sent it.
#[derive(Debug, Clone)]
pub enum Sent {
    /// A text file.
    Text(String, String),
    /// A picture of this size.
    Picture(String, u32, u32),
}

const PATHS: &[&str] = &[
    "about.md",
    "About.md",
    "now.md",
    "2026-01-02-first.md",
    "2026-03-04-second.md",
    "2026-13-01-bad.md",
    "notes/2026-02-01-shelf.md",
    "notes/_readme.md",
    "notes/README.md",
    "notes/deep/2026-05-05-x.md",
    "_readme.md",
    "README.md",
    "_footer.md",
    "Weird Name!.md",
    "!!!.md",
    "deck.pdf",
    "deck.docx",
    "notes/log.txt",
    "about/more.md",
    "notes.md",
    "2026-02-02-notes.md",
    "My Notes/a.md",
    "my-notes/b.md",
    "my-notes/README.md",
    "_drafts/x.md",
    "ink/x.md",
    "404.md",
    "notes/_ink.toml",
];

const TARGETS: &[&str] = &[
    "about.md",
    "now.md#me",
    "2026-01-02-first.md",
    "notes/_readme.md",
    "../about.md",
    "gone.md",
    "pics/a.png",
    "https://example.com/x",
    "mailto:a@b.test",
    "javascript:alert(1)",
    "#top",
    "/about/",
    "/old/x",
    "/feed.xml",
    "/pics/a.png",
    "/gone/#x",
    "../",
    "about.md#about",
    "//example.com/x",
    "notes/",
    "",
    "data:text/html,x",
];

impl Folders {
    /// A strategy for whole folders, up to `size` files.
    pub fn strategy(size: usize) -> impl Strategy<Value = Vec<Sent>> {
        let text = (select(PATHS), Self::markdown()).prop_map(|(path, body)| Sent::Text(path.to_owned(), body));
        let picture = (select(&["pics/a.png", "pics/b.png", "notes/c.png"][..]), 1u32..48, 1u32..48)
            .prop_map(|(path, w, h)| Sent::Picture(path.to_owned(), w, h));
        let settings = select(
            &[
                "title = \"x\"\n",
                "look = \"mono\"\n",
                "look = \"nope\"\n",
                "titel = 1\n",
                "feed = false\n",
                "math = \"typst\"\n",
            ][..],
        )
        .prop_map(|body| Sent::Text("_ink.toml".to_owned(), body.to_owned()));
        proptest::collection::vec(prop_oneof![6 => text, 2 => picture, 1 => settings], 0..size)
    }

    /// The folder as a case.
    #[must_use]
    pub fn case(entries: &[Sent]) -> Case {
        entries.iter().fold(Case::new("arbitrary"), |case, entry| match entry {
            Sent::Text(path, body) => case.file(path, body),
            Sent::Picture(path, w, h) => case.picture(path, *w, *h),
        })
    }

    fn markdown() -> impl Strategy<Value = String> {
        let front = prop_oneof![
            Just(String::new()),
            Just("---\ntitle: Front\ndate: 2026-04-01\n---\n".to_owned()),
            Just("---\nmath: typst\n---\n".to_owned()),
            Just("---\ndraft: true\n---\n".to_owned()),
            Just("---\naliases: [/old/x, nope, /index.html, /feed.xml/y, /about/index.html.br]\n---\n".to_owned()),
            Just("+++\ntitle = \"T\"\n+++\n".to_owned()),
            Just("---\ntitle: [broken\n---\n".to_owned()),
        ];
        (front, proptest::collection::vec(Self::block(), 0..8)).prop_map(|(front, blocks)| front + &blocks.join("\n\n"))
    }

    fn block() -> impl Strategy<Value = String> {
        let words = "[a-zA-Z]{1,8}( [a-zA-Z]{1,8}){0,5}";
        prop_oneof![
            words.prop_map(|w| format!("# {w}")),
            words.prop_map(|w| format!("## {w}")),
            (words, select(TARGETS)).prop_map(|(w, t)| format!("{w} [{w}]({t}) end.")),
            (words, select(TARGETS)).prop_map(|(w, t)| format!("![{w}]({t})")),
            words.prop_map(|w| format!("{w}[^n]\n\n[^n]: {w}")),
            words.prop_map(|w| format!("- [x] {w}\n- {w}\n  - nested")),
            words.prop_map(|w| format!("| a | b |\n|:--|--:|\n| {w} | 1 |")),
            words.prop_map(|w| format!("```rust\n{w}\n```")),
            words.prop_map(|w| format!("> [!NOTE]\n> {w}")),
            words.prop_map(|w| format!("<b onclick=\"x\">{w}</b>\n\n<script>{w}</script>")),
            formula().prop_map(|tex| format!("so ${tex}$ is")),
            formula().prop_map(|tex| format!("$${tex}$$")),
            "\\PC{0,60}",
        ]
    }
}
