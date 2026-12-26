use jiff::civil::Date;
use model::{Route, Slug};
use winnow::combinator::{alt, preceded, repeat};
use winnow::token::take_while;
use winnow::{Parser as _, Result};

/// An address with holes, as Hugo and Jekyll write them: `/:year/:month/:title/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern(Vec<Piece>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(String),
    Hole(Hole),
}

/// What a hole is filled with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString)]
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
    #[strum(
        serialize = "filename",
        serialize = "contentbasename",
        serialize = "slugorfilename",
        serialize = "slugorcontentbasename",
        serialize = "basename"
    )]
    Name,
    #[strum(serialize = "categories", serialize = "section", serialize = "sections", serialize = "path")]
    Folders,
    #[strum(serialize = "output_ext")]
    Extension,
}

/// What fills the holes.
#[derive(Debug, Clone, Copy)]
pub struct Filling<'a> {
    /// The day it was written.
    pub day: Option<Date>,
    /// The name of its file.
    pub name: &'a Slug,
    /// What its title makes of it, which is the name of the file to Jekyll.
    pub title: &'a Slug,
    /// What it says its address ends in, or its title.
    pub slug: &'a Slug,
    /// What it is filed under.
    pub folders: &'a [Slug],
}

impl Pattern {
    /// Those Jekyll has names for.
    const NAMED: [(&'static str, &'static str); 4] = [
        ("date", "/:categories/:year/:month/:day/:title:output_ext"),
        ("pretty", "/:categories/:year/:month/:day/:title/"),
        ("ordinal", "/:categories/:year/:y_day/:title:output_ext"),
        ("none", "/:categories/:title:output_ext"),
    ];
    /// What Jekyll does when nothing is said.
    pub const JEKYLL: &'static str = "date";

    /// Reads one, or finds the one of this name; `None` when it has a hole ink cannot fill.
    pub fn read(text: &str) -> Option<Self> {
        let named = Self::NAMED.iter().find(|(name, _)| *name == text).map(|(_, pattern)| *pattern);
        Self::pieces.parse(named.unwrap_or(text)).ok().map(Self)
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

    /// The address it gives; `None` when it asks for a day and there is none.
    pub fn fill(&self, with: Filling<'_>) -> Option<Route> {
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
    fn fill(self, with: Filling<'_>) -> Option<String> {
        Some(match self {
            Self::Year => format!("{:04}", with.day?.year()),
            Self::ShortYear => format!("{:02}", with.day?.year() % 100),
            Self::Month => format!("{:02}", with.day?.month()),
            Self::Moon => with.day?.month().to_string(),
            Self::Day => format!("{:02}", with.day?.day()),
            Self::Sun => with.day?.day().to_string(),
            Self::Yearday => format!("{:03}", with.day?.day_of_year()),
            Self::Name => with.name.to_string(),
            Self::Title => with.title.to_string(),
            Self::Slug => with.slug.to_string(),
            Self::Folders => with.folders.iter().map(Slug::as_str).collect::<Vec<_>>().join("/"),
            Self::Extension => ".html".to_owned(),
        })
    }
}
