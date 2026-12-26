use std::collections::BTreeMap;

use jiff::civil::{Date, DateTime};
use jiff::fmt::strtime;
use serde::{Deserialize, Serialize};
use toml::value::Datetime;

/// The values of a table of YAML or TOML, by name.
pub type Table = BTreeMap<String, Value>;

/// Any value of YAML or TOML.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// True or false.
    Flag(bool),
    /// A number without a point.
    Whole(i64),
    /// One with a point.
    Part(f64),
    /// A date of TOML; in YAML one is text.
    Stamp(Datetime),
    /// Words.
    Text(String),
    /// Several.
    List(Vec<Self>),
    /// A table in the table.
    Table(Table),
    /// Nothing.
    Empty(()),
}

impl Value {
    /// How Jekyll writes the time of a post.
    const TIMED: &'static str = "%Y-%m-%d %H:%M:%S %z";
    /// Where the words are in a table that says more than one thing of them.
    const OWN: [&'static str; 6] = ["path", "image", "src", "url", "relative", "name"];

    /// It as one word or line; the first of a list, and what a table is about.
    pub fn word(&self) -> Option<String> {
        match self {
            Self::Flag(flag) => Some(flag.to_string()),
            Self::Whole(number) => Some(number.to_string()),
            Self::Part(number) => Some(number.to_string()),
            Self::Stamp(stamp) => Some(stamp.to_string()),
            Self::Text(text) => Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
            Self::List(items) => items.first()?.word(),
            Self::Table(table) => Self::OWN.iter().find_map(|name| table.get(*name)?.word()),
            Self::Empty(()) => None,
        }
    }

    /// It as words, one or several.
    pub fn words(&self) -> Vec<String> {
        match self {
            Self::List(items) => items.iter().filter_map(Self::word).collect(),
            one => one.word().into_iter().collect(),
        }
    }

    /// It as names, which one text may hold several of with blanks between them, as Jekyll has it.
    pub fn names(&self) -> Vec<String> {
        match self {
            Self::Text(text) => text.split_whitespace().map(|name| name.trim_end_matches(',').to_owned()).collect(),
            other => other.words(),
        }
    }

    /// It as true or false.
    pub fn flag(&self) -> Option<bool> {
        match self {
            Self::Flag(flag) => Some(*flag),
            Self::Whole(number) => Some(*number != 0),
            // Hugo takes these for the same, and a draft is no page for a pair of quotes.
            Self::Text(text) => match text.trim().to_ascii_lowercase().as_str() {
                "true" | "t" | "1" | "yes" => Some(true),
                "false" | "f" | "0" | "no" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }

    /// The day it says, where it was written.
    pub fn day(&self) -> Option<Date> {
        let text = self.word()?;
        let timed = || strtime::parse(Self::TIMED, &text).ok()?.to_datetime().ok().map(DateTime::date);
        text.get(..10).and_then(|day| day.parse().ok()).or_else(timed)
    }

    /// What is at the end of a path of names.
    pub fn at(&self, path: &[&str]) -> Option<&Self> {
        match (path, self) {
            ([], found) => Some(found),
            ([name, rest @ ..], Self::Table(table)) => table.get(*name)?.at(rest),
            _ => None,
        }
    }
}
