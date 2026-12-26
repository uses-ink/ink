use std::str::FromStr;

use strum::VariantArray;

use crate::math::Notation;
use crate::{Either, Elsewhere, Gate, Lang, Look, Me, Signup, Zone};

/// Every key a writer may set, in front matter or in `_ink.toml`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, strum::Display, strum::EnumString, strum::VariantArray,
)]
#[strum(serialize_all = "lowercase")]
pub enum Key {
    /// Where the site lives; the host sets it.
    Address,
    /// Old addresses that lead here; for a site, those its feed had.
    Aliases,
    /// The writer's name.
    Author,
    /// Whether it opens with a list of its headings.
    Contents,
    /// The day of a post.
    Date,
    /// One sentence about it.
    Description,
    /// Kept off the site while true.
    Draft,
    /// Whether the site has a feed.
    Feed,
    /// The picture shown beside a link to it elsewhere.
    Image,
    /// The language it is written in.
    Lang,
    /// How it looks.
    Look,
    /// Whether its pages say that ink made them.
    Credit,
    /// The language formulas are typed in.
    Math,
    /// Other pages of the writer.
    Me,
    /// What takes in the mentions of its pages.
    Mentions,
    /// Where readers sign up to get its posts by mail.
    Newsletter,
    /// Whether the site can be searched.
    Search,
    /// The server its writer sends it to.
    Server,
    /// The series it is a part of.
    Series,
    /// Its tags.
    Tags,
    /// Where the days of posts begin.
    Timezone,
    /// Pictures and files that go up though no page links to them.
    Unlinked,
    /// The day it was last changed, as its writer says.
    Updated,
    /// Its title.
    Title,
}

impl Key {
    /// Those of the front matter of a writing.
    pub const WRITING: &[Self] = &[
        Self::Title,
        Self::Date,
        Self::Updated,
        Self::Description,
        Self::Draft,
        Self::Look,
        Self::Math,
        Self::Image,
        Self::Contents,
        Self::Lang,
        Self::Series,
        Self::Tags,
        Self::Aliases,
    ];
    /// Those of the front matter of a readme.
    pub const README: &[Self] =
        &[Self::Title, Self::Description, Self::Draft, Self::Look, Self::Math, Self::Image, Self::Aliases];
    /// Those of the front matter of what the page for lost addresses says.
    pub const LOST: &[Self] = &[Self::Title, Self::Draft, Self::Math];
    /// Those of the front matter of a footer.
    pub const FOOTER: &[Self] = &[Self::Draft, Self::Math];
    /// Those of the settings of a site.
    pub const SITE: &[Self] = &[
        Self::Title,
        Self::Description,
        Self::Look,
        Self::Math,
        Self::Lang,
        Self::Author,
        Self::Feed,
        Self::Aliases,
        Self::Search,
        Self::Credit,
        Self::Timezone,
        Self::Me,
        Self::Mentions,
        Self::Newsletter,
        Self::Server,
        Self::Unlinked,
    ];
    /// Those of the settings of a section.
    pub const SECTION: &[Self] = &[Self::Title, Self::Look, Self::Math, Self::Lang];
}

/// A value a writer types as text, and what it takes, for the note on one that is not it.
pub trait Value: FromStr {
    /// What it takes: `quiet, plain, mono or crayon`.
    fn wanted() -> String;
}

impl Value for String {
    fn wanted() -> String {
        "text".to_owned()
    }
}

impl Value for Look {
    fn wanted() -> String {
        Either(Self::VARIANTS).to_string()
    }
}

impl Value for Notation {
    fn wanted() -> String {
        Either(Self::VARIANTS).to_string()
    }
}

impl Value for Lang {
    fn wanted() -> String {
        "a language tag, like en or fr-CH".to_owned()
    }
}

impl Value for Elsewhere {
    fn wanted() -> String {
        "a whole address, like https://example.com/wren".to_owned()
    }
}

impl Value for Me {
    fn wanted() -> String {
        "a mail address, an account like @wren@social.example, or a whole address like https://example.com/wren"
            .to_owned()
    }
}

impl Value for Signup {
    fn wanted() -> String {
        "the whole address of a page where readers sign up, like https://example.com/join (a mail address goes in me)"
            .to_owned()
    }
}

impl Value for Gate {
    fn wanted() -> String {
        format!("a server, {}", Self::LIKE)
    }
}

impl Value for Zone {
    fn wanted() -> String {
        "a time zone, like Europe/Berlin".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{Look, Notation, Value};

    #[test]
    fn a_look_wants_one_of_the_looks() {
        assert_eq!(Look::wanted(), "quiet, plain, mono, magazine, gallery or crayon");
        assert_eq!(Notation::wanted(), "latex or typst");
    }
}
