use std::collections::BTreeMap;

use jiff::civil::Date;
use jiff::fmt::strtime::BrokenDownTime;
use serde::{Deserialize, Serialize};
use serde_saphyr::DuplicateKeyPolicy;
use toml::value::Datetime;

/// The values of a table of YAML or TOML, by name.
pub type Table = BTreeMap<String, Value>;

/// A table of YAML, if it can be read. A key that is there twice is no reason to lose a text: the last one counts, as it did there.
/// Only `true` and `false` are no words: a tag may be called `no`.
pub fn yaml(text: &str) -> Option<Table> {
    let options = serde_saphyr::options! { duplicate_keys: DuplicateKeyPolicy::LastWins, strict_booleans: true };
    serde_saphyr::from_str_with_options::<Option<Table>>(text, options).ok().map(Option::unwrap_or_default)
}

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

impl Default for Value {
    fn default() -> Self {
        Self::Empty(())
    }
}

impl Value {
    /// How a day may be written, whatever comes after it: the forms of
    /// <https://docs.ruby-lang.org/en/master/Date.html#method-c-parse>, which Jekyll reads by. One of numbers alone begins with the
    /// year, or nobody could tell the day from the month.
    const DAYS: [&'static str; 10] = [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y.%m.%d",
        "%b %d, %Y",
        "%B %d, %Y",
        "%b %d %Y",
        "%B %d %Y",
        "%d %b %Y",
        "%d %B %Y",
        "%a, %d %b %Y",
    ];
    /// Where the words are in a table that says more than one thing of a picture or a person:
    /// <https://github.com/jekyll/jekyll-seo-tag/blob/master/docs/advanced-usage.md>
    const OWN: [&'static str; 2] = ["path", "name"];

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

    /// The items of a list.
    pub fn items(&self) -> &[Self] {
        if let Self::List(items) = self { items } else { &[] }
    }

    /// What a table holds, by name.
    pub fn entries(&self) -> impl Iterator<Item = (&String, &Self)> {
        if let Self::Table(table) = self { Some(table) } else { None }.into_iter().flatten()
    }

    /// Takes one word or line out of it; what else it holds stays.
    pub fn take(&mut self) -> Option<String> {
        match self {
            Self::List(items) => items.iter_mut().find_map(Self::take),
            Self::Table(table) => Self::OWN.iter().find_map(|name| table.get_mut(*name)?.take()),
            one => {
                let word = one.word()?;
                *one = Self::default();
                Some(word)
            }
        }
    }

    /// Whether it says anything.
    pub fn says(&self) -> bool {
        match self {
            Self::List(items) => items.iter().any(Self::says),
            Self::Table(table) => table.values().any(Self::says),
            one => one.word().is_some(),
        }
    }

    /// Makes something else of each text in it.
    pub fn each(&mut self, make: &impl Fn(&str) -> String) {
        match self {
            Self::Text(text) => *text = make(text),
            Self::List(items) => items.iter_mut().for_each(|item| item.each(make)),
            Self::Table(table) => table.values_mut().for_each(|value| value.each(make)),
            _ => {}
        }
    }

    /// Every text in it, and its place.
    pub fn texts(&self, place: &str, texts: &mut Vec<(String, String)>) {
        match self {
            Self::Text(text) => texts.push((place.to_owned(), text.clone())),
            Self::List(items) => items.iter().for_each(|item| item.texts(place, texts)),
            Self::Table(table) => table.iter().for_each(|(name, value)| value.texts(&format!("{place}.{name}"), texts)),
            _ => {}
        }
    }

    /// The one of this name, be it in capitals or not.
    pub fn named<'a>(table: &'a mut Table, name: &str) -> Option<&'a mut Self> {
        table.iter_mut().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value)
    }

    /// Adds to a table what it does not say yet.
    pub fn merge(table: &mut Table, other: Table) {
        for (name, value) in other {
            match (Self::named(table, &name), value) {
                (None, value) => drop(table.insert(name, value)),
                (Some(Self::Table(table)), Self::Table(other)) => Self::merge(table, other),
                _ => {}
            }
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
            // Those YAML had before 1.2: https://yaml.org/type/bool.html
            Self::Text(text) => match text.to_lowercase().as_str() {
                "yes" | "on" | "true" => Some(true),
                "no" | "off" | "false" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether it says no.
    pub fn denies(&self) -> bool {
        self.flag() == Some(false)
    }

    /// Whether it says something, and not no.
    pub fn holds(&self) -> bool {
        self.says() && !self.denies()
    }

    /// Whether it says anything but yes or always.
    pub fn limits(&self) -> bool {
        self.says() && self.flag() != Some(true) && self.word().as_deref() != Some("always")
    }

    /// The day it says, where it was written.
    pub fn day(&self) -> Option<Date> {
        let text = self.word()?;
        let day = |form: &&str| {
            let day = BrokenDownTime::parse_prefix(form, &text).ok()?.0.to_date().ok()?;
            // A shorter year is the day or the month of a form that can be read in two ways.
            (day.year() >= 1000).then_some(day)
        };
        Self::DAYS.iter().find_map(day)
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
