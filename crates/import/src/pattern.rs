use crate::front::Front;
use jiff::civil::Date;
use model::Route;
use winnow::combinator::{alt, preceded, repeat};
use winnow::token::take_while;
use winnow::{Parser as _, Result};

/// An address with holes, as programs write them: `/:year/:month/:title/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern(Vec<Piece>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(String),
    Hole(Hole),
}

/// What a hole is filled with.
#[derive(Debug, Clone, PartialEq, Eq, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
enum Hole {
    Year,
    ShortYear,
    Month,
    #[strum(serialize = "i_month")]
    Moon,
    Day,
    #[strum(serialize = "i_day")]
    Sun,
    #[strum(serialize = "y_day", serialize = "yearday")]
    Yearday,
    Title,
    Slug,
    #[strum(serialize = "filename", serialize = "name", serialize = "contentbasename", serialize = "basename")]
    Name,
    #[strum(serialize = "slugorfilename", serialize = "slugorcontentbasename")]
    Either,
    #[strum(serialize = "categories", serialize = "category", serialize = "sections")]
    Folders,
    /// The outermost folder.
    Section,
    /// The folders and the name.
    Path,
    Collection,
    #[strum(serialize = "output_ext")]
    Extension,
    /// What its front matter says by this name.
    #[strum(default)]
    Said(String),
}

/// What fills the holes.
#[derive(Debug, Default)]
pub struct Filling<'a> {
    /// The day it was written.
    pub day: Option<Date>,
    /// The name of its file.
    pub name: String,
    /// What its title makes of it, which is the name of the file to Jekyll.
    pub title: String,
    /// What it says its address ends in, or its title.
    pub slug: Option<String>,
    /// What it is filed under.
    pub folders: Vec<String>,
    /// The collection it is in.
    pub among: Option<String>,
    /// What it says of itself, where any of that may fill a hole.
    pub said: Option<&'a Front>,
}

impl Pattern {
    /// Reads one.
    pub fn read(text: &str) -> Option<Self> {
        Self::pieces.parse(text).ok().map(Self)
    }

    fn pieces(input: &mut &str) -> Result<Vec<Piece>> {
        let hole = preceded(':', take_while(1.., |c: char| c.is_ascii_alphabetic() || c == '_'));
        let hole = hole.try_map(str::parse::<Hole>).map(Piece::Hole);
        let text = take_while(1.., |c| c != ':').map(|text: &str| Piece::Text(text.to_owned()));
        repeat(1.., alt((hole, text))).parse_next(input)
    }

    /// Whether what it gives ends in `/`, so that pages do too.
    pub fn closes(&self) -> bool {
        matches!(self.0.last(), Some(Piece::Text(text)) if text.ends_with('/'))
    }

    /// The address it gives; `None` when it asks for something and there is none.
    pub fn fill(&self, with: &Filling<'_>) -> Option<Route> {
        let mut address = String::from("/");
        for piece in &self.0 {
            address += &match piece {
                Piece::Text(text) => text.clone(),
                Piece::Hole(hole) => hole.fill(with)?,
            };
        }
        // A hole with nothing in it leaves two slashes side by side.
        let end = if address.ends_with('/') { "/" } else { "" };
        let parts: Vec<&str> = address.split('/').filter(|part| !part.is_empty()).collect();
        if parts.is_empty() { Some(Route::home()) } else { format!("/{}{end}", parts.join("/")).parse().ok() }
    }
}

impl Hole {
    fn fill(&self, with: &Filling<'_>) -> Option<String> {
        Some(match self {
            Self::Year => format!("{:04}", with.day?.year()),
            Self::ShortYear => format!("{:02}", with.day?.year() % 100),
            Self::Month => format!("{:02}", with.day?.month()),
            Self::Moon => with.day?.month().to_string(),
            Self::Day => format!("{:02}", with.day?.day()),
            Self::Sun => with.day?.day().to_string(),
            Self::Yearday => format!("{:03}", with.day?.day_of_year()),
            Self::Name => with.name.clone(),
            Self::Either => with.slug.clone().unwrap_or_else(|| with.name.clone()),
            Self::Title => with.title.clone(),
            Self::Slug => with.slug.clone().unwrap_or_else(|| with.title.clone()),
            Self::Folders => with.folders.join("/"),
            Self::Path => [with.folders.as_slice(), std::slice::from_ref(&with.name)].concat().join("/"),
            Self::Section => with.folders.first().cloned().unwrap_or_default(),
            Self::Collection => with.among.clone()?,
            Self::Extension => ".html".to_owned(),
            Self::Said(name) => with.said?.says(name)?,
        })
    }
}
