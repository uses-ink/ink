mod entries;
mod raw;
mod read;
mod syntax;
#[cfg(test)]
mod tests;

use model::{Diagnostic, Guess, Key, Misfit, Near, Problem, Value};

use crate::markdown::{Lines, Spot};
use raw::Raw;

use entries::{Entries, Entry};
use read::Read;
pub use syntax::{Fault, Syntax, Toml, Yaml};

/// A table a writer typed, read key by key: a value of the wrong kind or a key that means nothing is a note on
/// the place it was typed, never a failure.
pub struct Table<'a, S> {
    text: &'a str,
    lines: Lines,
    entries: Vec<Entry<S>>,
    used: &'a [Key],
    words: &'a Words,
    notes: Vec<Diagnostic>,
}

/// What a table's notes say, for what the table is.
pub struct Words {
    /// About a value of the wrong kind.
    pub misfit: fn(Misfit) -> Problem,
    /// About a key ink does not know.
    pub unknown: fn(Guess) -> Problem,
    /// About a key that does nothing here.
    pub idle: fn(Key) -> Problem,
}

/// A value and where it was typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed<T> {
    /// The value.
    pub value: T,
    /// Where.
    pub spot: Spot,
}

/// A key ink does not know.
pub struct Foreign<'t> {
    /// It as written.
    pub name: &'t str,
    /// Its value, as a note names it.
    pub text: String,
    /// Where the key is.
    pub spot: Spot,
}

impl<'a, S: Syntax> Table<'a, S> {
    /// Reads `text`, whose first line is line `first` of its file. The keys in `used` are those that mean
    /// something in this table.
    ///
    /// # Errors
    /// Why it does not parse, and where.
    pub fn read(text: &'a str, first: usize, used: &'a [Key], words: &'a Words) -> Result<Self, Fault> {
        let entries = if text.trim().is_empty() {
            Vec::new()
        } else {
            S::parse::<Option<Entries<S>>>(text)?.unwrap_or_default().0
        };
        Ok(Self { text, lines: Lines::new(text, first), entries, used, words, notes: Vec::new() })
    }

    /// The value of a key that takes one word or line, noted when it is not one it takes.
    pub fn value<T: Value>(&mut self, key: Key) -> Option<Typed<T>> {
        let found = self.take(self.filled(key), key, T::wanted, |raw| raw.word()?.parse().ok());
        self.noted(found)
    }

    /// The value of a key that takes a list, noted when it is something else, as is each item it does not take.
    pub fn list<T: Value>(&mut self, key: Key) -> Vec<Typed<T>> {
        let wanted = || "a list, like [one, two]".to_owned();
        let found = self.take(self.filled(key), key, wanted, |given| {
            let Raw::List(items) = &given.placed.value else { return None };
            Some(
                items
                    .iter()
                    .map(|item| Read { placed: item, text: given.text })
                    .map(|item| self.item(key, item))
                    .collect(),
            )
        });
        let items: Vec<Result<_, _>> = self.noted(found).map(|list| list.value).unwrap_or_default();
        items.into_iter().filter_map(|item| self.noted(item)).collect()
    }

    /// The value of a key that takes true or false. One left empty is neither, and what was meant cannot be told.
    ///
    /// # Errors
    /// The note on a value that is neither.
    pub fn flag(&self, key: Key) -> Result<Option<Typed<bool>>, Diagnostic> {
        self.take(
            self.given(key),
            key,
            || "true or false".to_owned(),
            |given| match given.placed.value {
                Raw::Flag(flag) => Some(flag),
                _ => None,
            },
        )
    }

    /// What is typed at a key, as one word or line.
    pub fn word(&self, key: Key) -> Option<String> {
        self.given(key)?.word()
    }

    /// Every key ink does not know.
    pub fn foreign(&self) -> impl Iterator<Item = Foreign<'_>> {
        self.entries.iter().filter(|(key, _)| key.value.parse::<Key>().is_err()).map(|(key, placed)| {
            let read = Read { placed, text: self.text };
            Foreign { name: &key.value, text: read.shown(), spot: self.lines.spot(key.at.clone()) }
        })
    }

    /// The value, or `None` once its note is taken.
    pub fn noted<T>(&mut self, found: Result<Option<T>, Diagnostic>) -> Option<T> {
        found.map_err(|note| self.notes.push(note)).ok().flatten()
    }

    /// Every note on the table, those on keys that mean nothing in it too.
    pub fn finish(mut self) -> Vec<Diagnostic> {
        for (key, _) in &self.entries {
            let name = &key.value;
            let problem = match name.parse::<Key>() {
                Ok(known) if self.used.contains(&known) => continue,
                Ok(known) => (self.words.idle)(known),
                Err(_) => (self.words.unknown)(Guess { written: name.clone(), near: Near::of(name, self.used) }),
            };
            self.notes.push(self.lines.spot(key.at.clone()).note(problem));
        }
        self.notes
    }

    /// What is typed at a key.
    fn given(&self, key: Key) -> Option<Read<'_, S>> {
        let name = key.to_string();
        let entry = self.entries.iter().find(|(typed, _)| typed.value == name && self.used.contains(&key));
        entry.map(|(_, placed)| Read { placed, text: self.text })
    }

    /// The same, when it is anything: a key left empty is as good as none.
    fn filled(&self, key: Key) -> Option<Read<'_, S>> {
        self.given(key).filter(|given| !matches!(given.placed.value, Raw::Empty))
    }

    fn take<T>(
        &self,
        given: Option<Read<'_, S>>,
        key: Key,
        wanted: impl Fn() -> String,
        read: impl Fn(Read<'_, S>) -> Option<T>,
    ) -> Result<Option<Typed<T>>, Diagnostic> {
        let Some(given) = given else { return Ok(None) };
        let spot = self.lines.spot(given.range());
        if let Some(value) = read(given) {
            return Ok(Some(Typed { value, spot }));
        }
        let empty = matches!(given.placed.value, Raw::Empty);
        let text = if empty { String::new() } else { given.shown() };
        Err(spot.note((self.words.misfit)(Misfit { key, text, wanted: wanted() })))
    }

    fn item<T: Value>(&self, key: Key, item: Read<'_, S>) -> Result<Option<Typed<T>>, Diagnostic> {
        let spot = self.lines.spot(item.range());
        let misfit = || Misfit { key, text: format!("a list with {} in it", item.shown()), wanted: T::wanted() };
        let value =
            item.word().and_then(|word| word.parse().ok()).ok_or_else(|| spot.note((self.words.misfit)(misfit())))?;
        Ok(Some(Typed { value, spot }))
    }
}
