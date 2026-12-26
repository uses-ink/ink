use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::{Address, Card, Change, Filing, Path, Secret, Sole};

/// The letters a terminal has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Letters {
    /// All that a page is drawn with.
    #[default]
    All,
    /// Few beyond those of a keyboard.
    Few,
}

/// What the report of a build is to tell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tells {
    /// What is new since the last one somebody could hear.
    #[default]
    News,
    /// How the whole site stands.
    All,
    /// Nothing that anyone hears, as when the server builds of its own accord: the next is told against the last that
    /// somebody could.
    Nobody,
}

impl Tells {
    /// What the builds that follow, for the pictures, are to tell. After one that told no news nobody listens for any, and
    /// it stays for the next that does.
    #[must_use]
    pub const fn later(self) -> Self {
        match self {
            Self::News => Self::News,
            Self::All | Self::Nobody => Self::Nobody,
        }
    }
}

/// What a server asks of the program that builds one writer's site: one build of the folder as it is now. It gets two
/// [`Answer`]s, each a line of JSON like this.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    /// The time it is built at.
    pub now: Timestamp,
    /// What the report is to tell.
    pub tells: Tells,
    /// Whether the folder is as it was, and only its pictures were shrunk since: then there is no report without news.
    pub again: bool,
    /// The files and folders that whoever hears the answer sent, and whether each was there before. They are news to them,
    /// also when an earlier build took them in and told somebody else.
    #[serde_as(as = "BTreeMap<DisplayFromStr, DisplayFromStr>")]
    pub sent: BTreeMap<Path, Change>,
    /// Of the pictures that wait to be shrunk it names those after this one: the others were tried.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub after: Option<Path>,
    /// The writer's own domain, when the site is served there: its links are made for it.
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub front: Option<Address>,
    /// What the addresses of drafts are made from.
    pub secret: Option<Secret>,
    /// Whether the report is in colour.
    pub colour: bool,
    /// What the terminal it is told on can show.
    pub letters: Letters,
}

/// What that program says to an [`Order`]: how the build went, then that it is ready for another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Answer {
    /// The site is live.
    Live {
        /// What there is to say of the files.
        report: String,
        /// The one file it was about, if it was one.
        sole: Option<Sole>,
        /// What became of each file, when the whole site is told of.
        files: Filing,
        /// When the next post that waits is due.
        next: Option<Timestamp>,
        /// What it goes without until someone [makes](Batch) it.
        wants: Wants,
    },
    /// The site is as it was, for a reason that is in the folder.
    Refused {
        /// That reason.
        report: String,
        /// The file in the way and where, when it is one, for a visit to open it there.
        files: Filing,
    },
    /// The site is as it was, for there is no more room where sites are written.
    Full,
    /// What was left to do is done.
    Settled {
        /// Whether the site is safe on the disk, so that a power cut leaves it.
        safe: bool,
        /// Whether something of it is not done for want of room.
        short: bool,
        /// What went wrong meanwhile, for who runs the server.
        trouble: Option<String>,
    },
}

/// What is still to be made for a file: the copies of a picture, or the card of a page.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Want {
    /// The picture, or what the page is made from.
    #[serde_as(as = "DisplayFromStr")]
    pub file: Path,
    /// The most bytes of memory it takes.
    pub cost: u64,
    /// The card, unless it is a picture that waits.
    pub card: Option<Card>,
    /// Whether smaller copies of it wait, which a writer is told of.
    pub smaller: bool,
    /// Whether the picture is to be made for the feed too.
    pub mailed: bool,
}

/// What a site can be live without, and waits for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wants {
    /// The next to be tried by the names of their files, as many as were asked for.
    pub first: Vec<Want>,
    /// How many pictures wait, tried or not. Of cards nobody is told.
    pub pictures: usize,
}

/// What a server asks of the program that makes what waits, and puts it in the cache of the writer: the next build finds it
/// there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Batch {
    /// Make these.
    Make(Vec<Want>),
    /// Note that this one cannot be made, for it ended whoever tried: the next build goes without.
    Refuse(Want),
}

#[cfg(test)]
mod tests {
    use super::Tells;

    #[test]
    fn after_a_build_that_told_no_news_the_rounds_for_the_pictures_tell_none() {
        assert_eq!(
            [Tells::News, Tells::All, Tells::Nobody].map(Tells::later),
            [Tells::News, Tells::Nobody, Tells::Nobody]
        );
    }
}
