use std::collections::BTreeSet;

use jiff::civil::Date;
use model::Key;
use url::Url;

use crate::engine::Hiding;
use crate::front::Own;
use crate::table::{Table, Value};

/// What settings or front matter say. Something is taken from it once, and what nobody took is what ink has nothing for.
#[derive(Debug, Clone, Default)]
pub struct Said {
    all: Table,
    /// The tables something was looked for in, of which the rest is named one by one.
    opened: BTreeSet<String>,
}

impl From<Table> for Said {
    fn from(all: Table) -> Self {
        Self { all, opened: BTreeSet::new() }
    }
}

impl Said {
    /// Adds what is said elsewhere of the setting `place`, where nothing is said yet; `""` is all of them.
    pub fn add(&mut self, place: &str, table: Table) {
        let table = place
            .split('.')
            .rev()
            .filter(|name| !name.is_empty())
            .fold(table, |table, name| Table::from([(name.to_owned(), Value::Table(table))]));
        Value::merge(&mut self.all, table);
    }

    /// Lets what is said in the table `place` count before what is said around it.
    pub fn lift(&mut self, place: &str) {
        if let Some(Value::Table(mut table)) = self.at(place).map(std::mem::take) {
            Value::merge(&mut table, std::mem::take(&mut self.all));
            self.all = table;
        }
    }

    /// What is at a place like `params.author`, whose names are the same in capitals.
    fn at(&mut self, place: &str) -> Option<&mut Value> {
        let mut table = &mut self.all;
        let names: Vec<&str> = place.split('.').collect();
        let (last, above) = names.split_last()?;
        let mut path = String::new();
        for name in above {
            path += &name.to_lowercase();
            self.opened.insert(path.clone());
            path.push('.');
            let Some(Value::Table(inner)) = Value::named(table, name) else { return None };
            table = inner;
        }
        Value::named(table, last)
    }

    /// Takes the first there is of these, in a form that ink has a use for.
    fn first<T>(&mut self, places: &[impl AsRef<str>], take: impl Fn(&mut Value) -> Option<T>) -> Option<T> {
        places.iter().map(AsRef::as_ref).find_map(|place| {
            let taken = take(self.at(place)?)?;
            self.opened.insert(place.to_lowercase());
            Some(taken)
        })
    }

    /// Takes one word or line.
    pub fn word(&mut self, places: &[impl AsRef<str>]) -> Option<String> {
        self.first(places, Value::take)
    }

    /// Takes all words of a list, or the one there is.
    pub fn words(&mut self, places: &[impl AsRef<str>]) -> Option<Vec<String>> {
        self.first(places, |value| Some(std::mem::take(value).words()).filter(|words| !words.is_empty()))
    }

    /// Takes all names in any of these, each of which may hold several in one text.
    pub fn names(&mut self, places: &[impl AsRef<str>]) -> Vec<String> {
        places.iter().flat_map(|place| self.whole(place.as_ref()).names()).collect()
    }

    /// Takes a yes or no.
    pub fn flag(&mut self, places: &[impl AsRef<str>]) -> Option<bool> {
        self.first(places, |value| {
            let flag = value.flag()?;
            *value = Value::default();
            Some(flag)
        })
    }

    /// Takes a day.
    pub fn day(&mut self, places: &[impl AsRef<str>]) -> Option<Date> {
        self.first(places, |value| {
            let day = value.day()?;
            *value = Value::default();
            Some(day)
        })
    }

    /// What is said first of these, when it is no day; it stays there. A yes or no is about something else.
    pub fn odd(&mut self, places: &[impl AsRef<str>]) -> Option<(String, String)> {
        let said = places.iter().map(AsRef::as_ref).find_map(|place| {
            let value = self.at(place).filter(|value| value.flag().is_none())?;
            Some((place.to_owned(), value.word()?, value.day().is_none()))
        });
        said.filter(|(.., odd)| *odd).map(|(place, text, _)| (place, text))
    }

    /// What is said by this name, which stays there.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.all.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value)
    }

    /// Takes the first of these that says what its rule has, by its name.
    pub fn which<'a>(&mut self, rules: impl IntoIterator<Item = &'a Hiding>) -> Option<String> {
        rules.into_iter().find_map(|(place, says)| {
            self.at(place).filter(|value| says(value)).map(std::mem::take)?;
            self.opened.insert(place.to_lowercase());
            Some((*place).to_owned())
        })
    }

    /// The names under which a day is said.
    pub fn days(&self) -> Vec<String> {
        self.all.iter().filter(|(_, value)| value.day().is_some()).map(|(name, _)| name.clone()).collect()
    }

    /// The one word or line said by this name, which stays there.
    pub fn line(&self, name: &str) -> Option<String> {
        self.all.get(name).filter(|value| !matches!(value, Value::List(_) | Value::Table(_)))?.word()
    }

    /// Makes something else of each text.
    pub fn each(&mut self, make: impl Fn(&str) -> String) {
        self.all.values_mut().for_each(|value| value.each(&make));
    }

    /// Takes a table, or a list, whole.
    pub fn whole(&mut self, place: &str) -> Value {
        self.at(place).map(std::mem::take).unwrap_or_default()
    }

    /// Takes the words in a table, by name.
    pub fn table(&mut self, place: &str) -> Vec<(String, String)> {
        let Some(Value::Table(table)) = self.at(place) else { return Vec::new() };
        let words = table.iter_mut().filter(|(_, value)| !matches!(value, Value::Table(_)));
        words.filter_map(|(name, value)| Some((name.clone(), value.take()?))).collect()
    }

    /// Takes the address of the site.
    pub fn url(&mut self, place: &str) -> Option<Url> {
        Url::parse(&self.word(&[place])?).ok()
    }

    /// The names in a table.
    pub fn keys(&mut self, place: &str) -> Vec<String> {
        if let Some(Value::Table(table)) = self.at(place) { table.keys().cloned().collect() } else { Vec::new() }
    }

    /// Takes the settings ink has as well.
    pub fn own(&mut self, keys: &[(Key, &[&str])]) -> Own {
        let mut own = Own::default();
        for (key, places) in keys {
            own.say(*key, self.word(places).map(Value::Text));
        }
        own
    }

    /// Every text that is left, and its place.
    pub fn texts(&self) -> Vec<(String, String)> {
        let mut texts = Vec::new();
        for (name, value) in &self.all {
            value.texts(name, &mut texts);
        }
        texts
    }

    /// The names of what nobody took.
    pub fn left(&self) -> Vec<String> {
        let mut left = Vec::new();
        self.rest(&self.all, "", &mut left);
        left
    }

    fn rest(&self, table: &Table, above: &str, left: &mut Vec<String>) {
        for (name, value) in table.iter().filter(|(_, value)| value.says()) {
            let name = format!("{above}{name}");
            match value {
                Value::Table(inner) if self.opened.contains(&name.to_lowercase()) => {
                    self.rest(inner, &format!("{name}."), left);
                }
                _ => left.push(name),
            }
        }
    }
}
