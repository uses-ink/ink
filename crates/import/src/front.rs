use std::collections::BTreeMap;

use jiff::civil::Date;
use model::Key;
use serde::ser::{Serialize, SerializeMap as _, Serializer};
use site::{Cut, Fence};

use crate::engine::Engine;
use crate::field::Field;
use crate::table::{Table, Value};

/// What a file says of itself before its text, by what it means.
#[derive(Debug, Default)]
pub struct Front {
    values: BTreeMap<Field, Vec<Value>>,
    /// The names ink has nothing for.
    pub left: Vec<String>,
    /// Whether it says something of who may see it that ink cannot keep to.
    pub hides: bool,
    /// Whether it says something of all in its folder, which ink does not do.
    pub cascades: bool,
    given: bool,
    filed: Vec<String>,
    names: Vec<String>,
}

/// A writing cut into its front matter and its text.
#[derive(Debug)]
pub struct Written<'a> {
    /// The front matter.
    pub front: Front,
    /// The text after it.
    pub body: &'a str,
}

impl<'a> Written<'a> {
    /// Reads a file; `None` when its front matter does not parse, and it is better left as it is.
    pub fn read(text: &'a str, engine: Engine) -> Option<Self> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let Some(Ok(Cut { fence, inside, body, .. })) = Cut::of(text) else {
            return Some(Self { front: Front::default(), body: text });
        };
        let table: Option<Table> = match fence {
            _ if inside.trim().is_empty() => None,
            Fence::Yaml => serde_saphyr::from_str(inside).ok()?,
            Fence::Toml => Some(toml::from_str(inside).ok()?),
        };
        Some(Self { front: Front::of(table.unwrap_or_default(), engine), body })
    }
}

impl Front {
    const FILED: [&'static str; 2] = ["categories", "category"];

    fn of(table: Table, engine: Engine) -> Self {
        let mut front = Self { given: true, ..Self::default() };
        for (name, value) in table {
            if Self::FILED.contains(&name.as_str()) {
                front.filed = value.names();
            }
            match name.parse::<Field>() {
                // What a note is called in links to it, and no address.
                Ok(field) if !engine.means(field) => front.names = value.words(),
                // A day that cannot be read is told of, for the file is no post without it.
                Ok(Field::Date) if value.day().is_none() && value.word().is_some() => front.left.push(name),
                Ok(Field::Hidden) => {
                    front.hides |= value.flag() != Some(false);
                    front.left.push(name);
                }
                Ok(Field::Cascade) => {
                    front.cascades = true;
                    front.left.push(name);
                }
                Ok(field) => front.values.entry(field).or_default().push(value),
                Err(_) => front.left.push(name),
            }
        }
        front
    }

    /// Whether there is any, be it empty.
    pub fn given(&self) -> bool {
        self.given
    }

    fn all(&self, field: Field) -> impl Iterator<Item = &Value> {
        self.values.get(&field).into_iter().flatten()
    }

    /// The first word or line said of a thing.
    pub fn word(&self, field: Field) -> Option<String> {
        self.all(field).find_map(Value::word)
    }

    /// Every word said of it, each once.
    pub fn words(&self, field: Field) -> Vec<String> {
        let mut words: Vec<String> = Vec::new();
        for word in self.all(field).flat_map(|value| if field == Field::Tags { value.names() } else { value.words() }) {
            if !words.contains(&word) {
                words.push(word);
            }
        }
        words
    }

    /// What it says to a question.
    pub fn flag(&self, field: Field) -> Option<bool> {
        self.all(field).find_map(Value::flag)
    }

    /// What it is filed under, which Jekyll puts in the address.
    pub fn filed(&self) -> &[String] {
        &self.filed
    }

    /// What else a note is called in links to it, which is what aliases are in Obsidian.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// The day it gives.
    pub fn day(&self) -> Option<Date> {
        self.all(Field::Date).find_map(Value::day)
    }
}

/// Front matter or settings of ink's, in the order they are written.
#[derive(Debug, Default)]
pub struct Own(Vec<(Key, Value)>);

impl Own {
    /// Adds a key, if there is something to say.
    pub fn say(&mut self, key: Key, value: Option<Value>) {
        self.0.extend(value.map(|value| (key, value)));
    }

    /// Adds a key with a list, if there is something in it.
    pub fn list(&mut self, key: Key, words: Vec<String>) {
        let items: Vec<Value> = words.into_iter().map(Value::Text).collect();
        self.say(key, (!items.is_empty()).then_some(Value::List(items)));
    }

    /// Only the keys that mean something in this kind of file.
    pub fn only(mut self, used: &[Key]) -> Self {
        self.0.retain(|(key, _)| used.contains(key));
        self
    }

    /// Whether nothing is said.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Serialize for Own {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(&key.to_string(), value)?;
        }
        map.end()
    }
}
