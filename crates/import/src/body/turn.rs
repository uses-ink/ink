use std::fmt;

use super::{Around, Near, Tag};

/// What a mark of another program becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    /// It stays: ink has nothing like it.
    Leave,
    /// What the page says of itself by this name.
    Said(String),
    /// This text.
    Put(String),
    /// With all up to its end, a block of code.
    Code(Code),
    /// With all up to its end, what is between, untouched.
    Keep,
    /// With all up to its end, nothing.
    Drop,
    /// A line in its place, and what is between is read like the rest.
    Under(String),
    /// With all up to its end, a quote with this below it.
    Quote(String),
}

/// A block of code, as a program shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Code {
    /// The language.
    pub lang: String,
    /// What stands above it.
    pub above: String,
    /// Whether more is said of how to show it than markdown can.
    pub plainer: bool,
}

impl Code {
    /// Code whose tag says the language first, and then how to show it.
    pub fn of(tag: &Tag) -> Self {
        Self { lang: tag.first().unwrap_or_default().to_owned(), plainer: tag.more(), ..Self::default() }
    }
}

impl Turn {
    /// The page of a film there, up to its id.
    pub const YOUTUBE: &str = "https://www.youtube.com/watch?v=";

    /// A picture, with words for those who cannot see it.
    pub fn picture(words: &str, place: &str, title: Option<&str>) -> Self {
        Self::Put(format!("![{words}]({})", Target { place, title: title.unwrap_or_default() }))
    }

    /// A picture with all that Hugo shows of one: <https://gohugo.io/shortcodes/figure/>
    pub fn figure(tag: &Tag) -> Self {
        let Some(src) = tag.named("src") else { return Self::Leave };
        let credit = tag.named("attr").map(|name| {
            let link = tag.named("attrlink").map(|to| Self::link(name, to));
            link.map_or_else(|| name.to_owned(), |link| link.text().to_owned())
        });
        let below: Vec<&str> = tag.named("caption").into_iter().chain(credit.as_deref()).collect();
        Self::picture(tag.named("alt").unwrap_or_default(), src, None)
            .leading(tag.named("link"))
            .under(tag.named("title"))
            .under(Some(&below.join(" ")))
    }

    /// The text there is instead of a mark.
    pub fn text(&self) -> &str {
        if let Self::Put(text) = self { text } else { "" }
    }

    /// The same, leading somewhere when there is a place to lead to.
    pub fn leading(self, to: Option<&str>) -> Self {
        match (self, to) {
            (Self::Put(shown), Some(to)) => Self::Put(format!("[{shown}]({})", Target { place: to, title: "" })),
            (turn, _) => turn,
        }
    }

    /// The place of a link: brackets keep a space in it from ending it.
    pub fn place(place: &str) -> Self {
        Self::Put(Target { place, title: "" }.to_string())
    }

    /// The same, with these words below it.
    pub fn under(self, words: Option<&str>) -> Self {
        match (self, words.map(str::trim).filter(|words| !words.is_empty())) {
            (Self::Put(shown), Some(words)) => {
                Self::Put(format!("{shown}\n\n{}", Around::Mark("*", "em").wrap(words, Near::default())))
            }
            (turn, _) => turn,
        }
    }

    /// A link with these words.
    pub fn link(words: &str, place: &str) -> Self {
        Self::Put(format!("[{words}]({})", Target { place, title: "" }))
    }

    /// A link to the page of `id` on a site: no page of ink's loads anything from elsewhere.
    pub fn web(site: &str, id: &str) -> Self {
        Self::Put(format!("<{site}{id}>"))
    }

    /// A link to a film.
    pub fn youtube(id: &str) -> Self {
        Self::web(Self::YOUTUBE, id)
    }

    /// The same on any site for the `id` in `tag`, by the title when it has one.
    pub fn film(site: &str, tag: &Tag) -> Self {
        let Some(id) = tag.either("id") else { return Self::Leave };
        tag.named("title").map_or_else(|| Self::web(site, id), |title| Self::link(title, &format!("{site}{id}")))
    }
}

/// Where a link leads and what it says when pointed at, as markdown has them between its round brackets.
#[derive(Debug, Clone, Copy)]
pub struct Target<'a> {
    /// Where.
    pub place: &'a str,
    /// The words; empty for none.
    pub title: &'a str,
}

impl fmt::Display for Target<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.place.contains([' ', '(', ')']) { write!(f, "<{}>", self.place) } else { f.write_str(self.place) }?;
        if self.title.is_empty() { Ok(()) } else { write!(f, " \"{}\"", self.title.replace('"', "\\\"")) }
    }
}
