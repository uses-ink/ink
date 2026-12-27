use std::collections::BTreeSet;
use std::sync::Arc;

use jiff::civil::Date;
use model::{Key, Path, Place, Route, Special};

use crate::config::Config;
use crate::engine::Program;
use crate::front::{Front, Other, Own, Written};
use crate::stand::Stand;
use crate::table::Value;

/// A file on its way.
pub struct Moving<'a> {
    /// The file it was.
    pub from: &'a Path,
    /// Where it goes.
    pub stand: Stand,
    /// What it says, when it is a writing that can be read.
    pub written: Option<Written<'a>>,
    /// All of it, when it is one that cannot.
    pub unread: Option<&'a str>,
    /// Whether there is front matter and no text.
    pub blank: bool,
    /// What keeps it from readers beside that: a name in its front matter, or where that is said for many files.
    pub hidden: BTreeSet<String>,
    /// Whether it says it is a draft, as ink reads it.
    pub held: bool,
    /// All that is in it.
    pub bytes: &'a Arc<[u8]>,
}

impl Moving<'_> {
    /// The address it had.
    pub fn old(&self, program: &'static dyn Program, front: &Front, config: &Config) -> Option<Route> {
        // Only a writing has one that ink's may be another than.
        self.stand.slug()?;
        program.route(&self.stand, front, config)
    }

    /// Whether ink does not show it.
    pub fn draft(&self) -> bool {
        self.stand.draft || self.held || !self.hidden.is_empty() || self.odd().is_some()
    }

    /// What stands for a day that it needs and nobody can tell.
    pub fn odd(&self) -> Option<&(String, String)> {
        self.written.as_ref()?.front.odd.as_ref().filter(|_| self.stand.dated)
    }

    /// The old addresses it says it had.
    pub fn aliases(&self, front: &Front) -> Vec<String> {
        front.aliases.iter().map(|alias| self.alias(alias)).collect()
    }

    /// An old address whole: one without a slash is read from the folder of its page, by
    /// <https://gohugo.io/content-management/urls/#aliases>.
    fn alias(&self, written: &str) -> String {
        if written.starts_with('/') || written.contains("://") {
            return written.to_owned();
        }
        let whole = self.stand.above().chain([written]).collect::<Vec<_>>().join("/");
        let end = if written.ends_with('/') { "/" } else { "" };
        match Place::typed(&whole) {
            Ok(Place::At(path)) => format!("/{path}{end}"),
            _ => written.to_owned(),
        }
    }

    /// Whether this is the address it has on a site of ink's.
    fn at(&self, alias: &str) -> bool {
        let (own, alias) = (self.stand.route(), alias.parse::<Route>().ok());
        alias.is_some_and(|alias| own == alias.paged() || own == Some(alias))
    }

    /// The day by a name of themes, when nothing else says when a post is of.
    pub fn themed(&self, front: &Front) -> Option<Date> {
        front.themed.filter(|_| self.stand.dated && front.day.or(self.stand.day()).is_none())
    }

    /// What it says for ink, `held` when nobody is to see it before its writer did.
    pub fn front(&self, front: &Front, other: &Other, route: Option<Route>, held: bool) -> Own {
        // ink shows a post from its day on, which may be no earlier than it was to be seen there.
        let day = front.day.or(self.stand.day()).or(self.themed(front)).max(front.out);
        let day = day.filter(|day| self.stand.dated && self.stand.day() != Some(*day));
        let mut aliases: Vec<String> = Vec::new();
        for alias in self.aliases(front).into_iter().chain(route.map(|route| route.to_string())) {
            if !aliases.contains(&alias) && !self.at(&alias) {
                aliases.push(alias);
            }
        }
        let mut own = Own::default();
        own.say(Key::Title, front.title.clone().map(Value::Text));
        // As it was written, so that a build points at it.
        let day = day.map(|day| day.to_string()).or_else(|| self.odd().map(|(_, text)| text.clone()));
        own.say(Key::Date, day.map(Value::Text));
        own.say(Key::Updated, front.updated.map(|day| Value::Text(day.to_string())));
        own.say(Key::Description, front.description.clone().map(Value::Text));
        own.say(Key::Draft, (held || self.draft()).then_some(Value::Flag(true)));
        own.say(Key::Image, other.picture.clone().map(Value::Text));
        own.say(Key::Contents, front.contents.map(Value::Flag));
        own.say(Key::Series, front.series.clone().map(Value::Text));
        own.list(Key::Tags, front.tags());
        own.list(Key::Aliases, aliases);
        let readme = Special::of(&self.stand.to) == Some(Special::Readme);
        own.only(if readme { Key::README } else { Key::WRITING })
    }
}
