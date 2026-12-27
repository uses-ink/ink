mod own;

use std::collections::BTreeSet;

use jiff::civil::Date;
use model::{Key, Route};
use site::{Cut, Fence};

pub use own::Own;

use crate::engine::{Hiding, Program};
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
    /// The day a name says that themes use: the one of its file counts before that.
    pub themed: Option<Date>,
    /// The day from which it is to be seen, when that is said apart.
    pub out: Option<Date>,
    /// What stands where the day should, by its name there, when ink cannot tell which day it is.
    pub odd: Option<(String, String)>,
    /// The name by which it says that not everybody may read it, or only for a time.
    pub hides: Option<String>,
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
        // What counts first is the day, and no other is when that is none.
        let odd = said.odd(&days);
        let out = said.clone().day(&places(Field::Out));
        let day = if odd.is_none() { said.day(&days) } else { None };
        let themed = if odd.is_none() && day.is_none() { said.clone().day(&Field::PUBLISHED) } else { None };
        let changed = if day.or(themed).is_some() { Field::CHANGED.map(str::to_owned).to_vec() } else { Vec::new() };
        let mut front = Self {
            given: true,
            title: said.word(&places(Field::Own(Key::Title))),
            day,
            themed,
            out,
            odd,
            hides: Self::hidden(&mut said, program),
            // One without a day of its own is told of what it has for days, this among them.
            updated: said.day(&[places(Field::Own(Key::Updated)), changed].concat()),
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

    /// What plugins of several programs call the word a page is locked with, as
    /// <https://github.com/D0n9X1n/hexo-blog-encrypt> does, and the words themes have for a page that is in no list.
    const HIDES: [Hiding; 4] =
        [("password", Value::holds), ("private", Value::holds), ("hidden", Value::holds), ("unlisted", Value::holds)];

    /// The name by which a page is kept from readers, or shown only for a time: ink takes none down when its day has come.
    pub fn hidden(said: &mut Said, program: &dyn Program) -> Option<String> {
        said.which(program.hides().iter().chain(&Self::HIDES))
    }

    /// Whether it says anything by this name.
    pub fn has(&self, name: &str) -> bool {
        self.whole.get(name).is_some()
    }

    /// All it says by this name.
    pub fn value(&self, name: &str) -> Value {
        self.whole.get(name).cloned().unwrap_or_default()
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
    /// it names. Which of the writer's own names is that of its day nobody can tell: they are named, unless it is `dated`, by a name
    /// of themes or before that.
    pub fn other(&self, (dated, themed): (bool, bool), find: impl Fn(&str) -> Option<String>) -> Other {
        let mut rest = self.rest.clone();
        if themed {
            rest.day(&Field::PUBLISHED);
        }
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
        let days = if dated || themed { Vec::new() } else { rest.days() };
        let left = rest.left().into_iter().filter(|name| !days.contains(name)).collect();
        Other { picture: picture.map(|(_, to)| to), days, left }
    }

    /// The address it says it has.
    pub fn own(&self) -> Option<Route> {
        self.address.as_deref()?.parse().ok()
    }
}
