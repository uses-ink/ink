use std::ops::Range;

use html5gum::HtmlString;

use super::around::{Around, To};
use super::film::Film;
use super::{Given, hidden};
use crate::body::turn::Target;

/// What a tag of HTML means to a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// It goes around words.
    Around(Around),
    /// A picture, as markdown.
    Picture(String),
    /// The words for a picture that is not shown.
    Unseen(String),
    /// A film, a sound or a page in a window, if it says which.
    Film(Option<Film>),
    /// One more address of the film it is in.
    Source(Option<Film>),
    /// The line ends.
    Break,
    /// A line across the page.
    Rule,
    /// Nothing, but for how it looked.
    Plain,
    /// A block of its own.
    Block,
    /// A block of its own, whose words are marked.
    Said(Around),
    /// A heading.
    Heading(usize),
    /// A list, and the number it starts from.
    List(Option<u64>),
    Item,
    Quote,
    /// Words with their lines and blanks, in this language.
    Pre(String),
    Table,
    Row,
    /// A cell: whether it names a column, how many columns it is wide and whether it goes over several rows.
    Cell(bool, usize, bool),
    /// Markdown has nothing like it, nor like what is in it.
    Shut,
    /// Not a tag of HTML, or one that is nothing without its page.
    Odd,
}

impl Part {
    /// The tag of this name.
    pub fn of(name: &HtmlString, given: &Given) -> Self {
        if hidden::by(name, given).is_some() {
            return Self::Shut;
        }
        let film = || Self::source(given).map(|src| Film::new(&src));
        match String::from_utf8_lossy(name).as_ref() {
            "b" | "strong" | "mark" => Self::Around(Around::Mark("**", "strong")),
            "i" | "em" | "cite" | "dfn" | "var" => Self::Around(Around::Mark("*", "em")),
            "s" | "del" | "strike" => Self::Around(Around::Mark("~~", "del")),
            "sup" => Self::Around(Around::Tag("sup")),
            "sub" => Self::Around(Around::Tag("sub")),
            "q" => Self::Around(Around::Quote),
            "code" | "tt" | "kbd" | "samp" => Self::Around(Around::Code),
            "a" => Self::said(given, "href").map_or(Self::Plain, |place| {
                let title = Self::said(given, "title").unwrap_or_default();
                Self::Around(Around::Link(To { place, title }))
            }),
            "img" => Self::picture(given),
            "iframe" | "video" | "audio" | "embed" => Self::Film(film()),
            "source" => Self::Source(film()),
            "br" => Self::Break,
            "hr" => Self::Rule,
            "span" | "font" | "u" | "ins" | "small" | "big" | "abbr" | "acronym" | "time" | "wbr" | "picture"
            | "label" | "bdi" | "bdo" | "nobr" | "track" | "tbody" | "thead" | "tfoot" | "colgroup" | "col" => {
                Self::Plain
            }
            "p" | "div" | "center" | "section" | "article" | "main" | "header" | "footer" | "aside" | "nav"
            | "figure" | "details" | "address" | "hgroup" | "dl" | "dd" | "body" | "html" => Self::Block,
            "summary" | "dt" => Self::Said(Around::Mark("**", "strong")),
            "figcaption" | "caption" => Self::Said(Around::Mark("*", "em")),
            "h1" => Self::Heading(1),
            "h2" => Self::Heading(2),
            "h3" => Self::Heading(3),
            "h4" => Self::Heading(4),
            "h5" => Self::Heading(5),
            "h6" => Self::Heading(6),
            "ul" | "menu" => Self::List(None),
            "ol" => Self::List(Some(Self::number(given, "start").unwrap_or(1))),
            "li" => Self::Item,
            "blockquote" => Self::Quote,
            "pre" => Self::Pre(Self::lang(given).unwrap_or_default()),
            "table" => Self::Table,
            "tr" => Self::Row,
            cell @ ("td" | "th") => {
                let many = |name| Self::number(given, name).and_then(|many| usize::try_from(many).ok()).unwrap_or(1);
                Self::Cell(cell == "th", many("colspan").min(Self::WIDEST), many("rowspan") > 1)
            }
            "script" | "noscript" | "style" | "svg" | "math" | "form" | "button" | "select" | "textarea" | "object"
            | "canvas" | "template" | "title" => Self::Shut,
            _ => Self::Odd,
        }
    }

    /// The most columns one cell is taken to be wide.
    const WIDEST: usize = 32;

    /// Whether the tag alone is nothing in a line of text.
    pub fn vanishes(&self) -> bool {
        matches!(self, Self::Plain | Self::Block | Self::Said(_) | Self::Source(_) | Self::Around(_) | Self::Film(_))
    }

    /// What is left of such a tag: the words of two blocks are two words.
    pub fn gap(&self, text: &str, at: &Range<usize>) -> String {
        let word = |sign: Option<char>| sign.is_some_and(|sign| !sign.is_whitespace());
        let before = text.get(..at.start).and_then(|before| before.chars().next_back());
        let after = text.get(at.end..).and_then(|after| after.chars().next());
        let apart = matches!(self, Self::Block | Self::Said(_)) && word(before) && word(after);
        if apart { " ".to_owned() } else { String::new() }
    }

    /// What the tag says by this name, on one line.
    fn said(given: &Given, name: &str) -> Option<String> {
        let value =
            String::from_utf8_lossy(given.get(name.as_bytes())?).split_whitespace().collect::<Vec<_>>().join(" ");
        Some(value).filter(|value| !value.is_empty())
    }

    /// Where what it shows is. A page that loads that late says it in another word, which has `src` in its name too, and may have
    /// a stand-in in the usual one.
    fn source(given: &Given) -> Option<String> {
        let names = given.keys().filter(|name| name.ends_with(b"src"));
        let mut said = names.filter_map(|name| Self::said(given, std::str::from_utf8(name).ok()?));
        said.find(|src| !["data:", "about:"].iter().any(|none| src.starts_with(none)))
    }

    fn number(given: &Given, name: &str) -> Option<u64> {
        Self::said(given, name)?.parse().ok()
    }

    /// The language a class names, as programs that colour code read it.
    pub fn lang(given: &Given) -> Option<String> {
        let class = Self::said(given, "class")?;
        let lang =
            class.split(' ').find_map(|class| class.strip_prefix("language-").or(class.strip_prefix("lang-")))?;
        Some(lang.to_owned())
    }

    fn picture(given: &Given) -> Self {
        let alt = Self::said(given, "alt").unwrap_or_default();
        let alt = alt.replace(['[', ']', '|', '\\'], " ");
        let Some(src) = Self::source(given) else {
            // Its words stay, and the start of its address, for a build to tell that ink shows none that is in a page itself.
            let kind = Self::said(given, "src").and_then(|src| Some(src.split_once([';', ','])?.0.to_owned()));
            let said = kind.filter(|kind| !alt.trim().is_empty() && !kind.contains(['<', '>']));
            return said.map_or(Self::Odd, |kind| {
                Self::Unseen(format!("![{}]({})", alt.trim(), Target { place: &kind, title: "" }))
            });
        };
        let title = Self::said(given, "title").filter(|title| *title != alt).unwrap_or_default();
        Self::Picture(format!("![{}]({})", alt.trim(), Target { place: &src, title: &title.replace('|', " ") }))
    }
}
