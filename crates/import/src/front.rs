use std::collections::BTreeSet;

use jiff::civil::Date;
use model::{Key, Route};
use serde::ser::{Serialize, SerializeMap as _, Serializer};
use site::{Cut, Fence};

use crate::engine::Program;
use crate::field::Field;
use crate::said::Said;
use crate::table::{Table, Value, yaml};

/// What a file says of itself before its text, by what it means.
#[derive(Debug, Default)]
pub struct Front {
    /// Whether there is any, be it empty.
    pub given: bool,
    /// The title.
    pub title: Option<String>,
    /// The day.
    pub day: Option<Date>,
    /// What stands where the day should, by its name there, when ink cannot tell which day it is.
    pub odd: Option<(String, String)>,
    /// The day it was last changed.
    pub updated: Option<Date>,
    /// A sentence about it.
    pub description: Option<String>,
    /// Whether it lists its headings.
    pub contents: Option<bool>,
    /// What it is a part of.
    pub series: Option<String>,
    /// What it is about.
    pub tags: Vec<String>,
    /// What it is filed under, which some programs put in the address.
    pub filed: Vec<String>,
    /// Addresses it had before.
    pub aliases: Vec<String>,
    /// What else it is called in links to it.
    pub names: Vec<String>,
    /// The last part of its address.
    pub slug: Option<String>,
    /// Its whole address, unless it is worked out of a template.
    pub address: Option<String>,
    /// Where it may name a picture for it, the place that counts most first.
    pictures: Vec<String>,
    /// All it says.
    whole: Said,
    /// All else.
    rest: Said,
}

/// What front matter says under names that mean nothing to its program.
#[derive(Debug, Default)]
pub struct Other {
    /// The picture for it, as ink writes its place.
    pub picture: Option<String>,
    /// The names of days, when nothing gives it the one it needs.
    pub days: Vec<String>,
    /// The names ink has nothing for.
    pub left: Vec<String>,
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
    pub fn read(text: &'a str, program: &dyn Program) -> Option<Self> {
        let Cut { fence, inside, body, .. } = match Cut::of(text) {
            None => return Some(Self { front: Front::default(), body: text }),
            // Front matter that is not between two fences: ink's own above it would make a text of it.
            Some(cut) => cut.ok()?,
        };
        let table: Table = match fence {
            _ if inside.trim().is_empty() => Table::new(),
            Fence::Yaml => yaml(&program.front(inside))?,
            Fence::Toml => toml::from_str(inside).ok()?,
        };
        Some(Self { front: Front::of(table.into(), program), body })
    }
}

impl Front {
    fn of(mut said: Said, program: &dyn Program) -> Self {
        said.each(|text| program.said(text).to_owned());
        let whole = said.clone();
        let places = |field: Field| {
            let own = if let Field::Own(key) = field { Some(key.to_string()) } else { None };
            own.into_iter().chain(program.names(field).iter().map(|name| (*name).to_owned())).collect::<Vec<_>>()
        };
        let names = said.words(&places(Field::Names)).unwrap_or_default();
        let days = places(Field::Own(Key::Date));
        let day = said.day(&days);
        let mut front = Self {
            given: true,
            title: said.word(&places(Field::Own(Key::Title))),
            day,
            odd: if day.is_none() { said.odd(&days) } else { None },
            updated: said.day(&places(Field::Own(Key::Updated))),
            description: said.word(&places(Field::Own(Key::Description))),
            contents: said.flag(&places(Field::Own(Key::Contents))),
            series: said.word(&places(Field::Own(Key::Series))),
            tags: said.names(&places(Field::Own(Key::Tags))),
            filed: said.names(&places(Field::Filed)),
            aliases: said.words(&places(Field::Own(Key::Aliases))).unwrap_or_default(),
            names,
            slug: said.word(&places(Field::Slug)),
            address: said.word(&places(Field::Address)).filter(|address| !address.contains(['{', '}'])),
            pictures: places(Field::Own(Key::Image)),
            whole,
            rest: Said::default(),
        };
        // Read by ink itself, in all the ways there are to say it.
        said.flag(&["draft"]);
        said.flag(&["published", "publish"]);
        front.rest = said;
        front
    }

    /// The one word or line it says by this name.
    pub fn says(&self, name: &str) -> Option<String> {
        self.whole.line(name)
    }

    /// Every word it has for a tag, each once.
    pub fn tags(&self) -> Vec<String> {
        let mut seen = BTreeSet::new();
        self.filed.iter().chain(&self.tags).filter(|tag| seen.insert(*tag)).cloned().collect()
    }

    /// What is in the rest of it. The picture for it, by what `find` makes of an address, is the one it says it is, or the only one
    /// it names. Which of the writer's own names is that of its day nobody can tell: they are named, unless it is `dated`.
    pub fn other(&self, dated: bool, find: impl Fn(&str) -> Option<String>) -> Other {
        let mut rest = self.rest.clone();
        let named: Vec<_> =
            rest.texts().into_iter().filter_map(|(place, text)| Some((place, find(text.trim())?))).collect();
        let is = |wanted: &String| {
            let held = |place: &str| {
                place.strip_prefix(wanted.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            };
            named.iter().find(move |(place, _)| held(&place.to_lowercase()))
        };
        let only = || named.first().filter(|(_, first)| named.iter().all(|(_, other)| other == first));
        let picture = self.pictures.iter().find_map(is).or_else(only).cloned();
        if let Some((place, _)) = &picture {
            rest.word(&[place]);
        }
        let days = if dated { Vec::new() } else { rest.days() };
        let left = rest.left().into_iter().filter(|name| !days.contains(name)).collect();
        Other { picture: picture.map(|(_, to)| to), days, left }
    }

    /// The address it says it has.
    pub fn own(&self) -> Option<Route> {
        self.address.as_deref()?.parse().ok()
    }
}

/// Front matter or settings of ink's, in the order they are written.
#[derive(Debug, Clone, Default)]
pub struct Own(Vec<(Key, Value)>);

impl Own {
    /// Adds a key, if there is something to say.
    pub fn say(&mut self, key: Key, value: Option<Value>) {
        self.0.extend(value.map(|value| (key, value)));
    }

    /// Adds a key that is not there yet.
    pub fn or(&mut self, key: Key, value: Option<Value>) {
        if self.0.iter().all(|(there, _)| *there != key) {
            self.say(key, value);
        }
    }

    /// Adds a key with a list, if there is something in it.
    pub fn list(&mut self, key: Key, words: Vec<String>) {
        let items: Vec<Value> = words.into_iter().map(Value::Text).collect();
        self.say(key, (!items.is_empty()).then_some(Value::List(items)));
    }

    /// A file with these above its text.
    pub fn around(&self, body: &str) -> String {
        // It cannot fail: every key is a word, and no value holds a type YAML has not.
        match serde_saphyr::to_string(self) {
            Ok(text) if !self.is_empty() => {
                format!("---\n{}\n---\n\n{}", text.trim_end(), body.trim_start_matches(['\r', '\n']))
            }
            // A rule that was below the front matter would be the start of one: a line above keeps it a rule.
            _ if matches!(Cut::of(body), Some(Ok(_))) => format!("\n{body}"),
            _ => body.to_owned(),
        }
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
