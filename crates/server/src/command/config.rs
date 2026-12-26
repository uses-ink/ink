use std::ffi::OsStr;
use std::ops::Range;

use camino::Utf8PathBuf;
use clap::Id;
use exn::ResultExt;
use ink_server::Mistake;
use model::{Excerpt, Reason};
use toml::de::{DeTable, DeValue};

use super::setting::{Line, Place};

/// A file of settings: its tables are the sections of their keys.
pub struct Config {
    path: Utf8PathBuf,
    text: String,
}

impl Config {
    /// What the argument that names it is called.
    pub const ID: &str = "config";
    /// Where a machine that was set up as `deploy/` says has its settings: read when no other file is named.
    pub const USUAL: &str = "/etc/ink/ink.toml";

    /// Reads the file, and nothing of what it says yet.
    pub fn open(path: &Utf8PathBuf) -> exn::Result<Self, Mistake> {
        let text = std::fs::read_to_string(path).or_raise(|| Mistake::Unread { path: path.clone() })?;
        Ok(Self { path: path.clone(), text })
    }

    /// Every setting in it, each with a value it can have.
    pub fn values(&self, line: &Line) -> exn::Result<Vec<(Id, String)>, Mistake> {
        let table = DeTable::parse(&self.text).map_err(|error| {
            let end = self.text.len();
            Mistake::Config { at: self.at(error.span().unwrap_or(end..end), Reason::of(error.message()).to_string()) }
        })?;
        let mut values = Vec::new();
        self.walk(table.get_ref(), &[], line, &mut values)?;
        Ok(values)
    }

    fn walk(
        &self,
        table: &DeTable<'_>,
        above: &[&str],
        line: &Line,
        values: &mut Vec<(Id, String)>,
    ) -> exn::Result<(), Mistake> {
        for (word, value) in table {
            let path = [above, &[word.get_ref()]].concat();
            let key = || path.join(Line::DOT);
            let wrong = |label: String| Mistake::Value { key: key(), at: self.at(value.span(), label) };
            match (line.at(&path), value.get_ref()) {
                (Place::Section, DeValue::Table(inner)) => self.walk(inner, &path, line, values)?,
                (Place::Section, _) => exn::bail!(wrong("this is a section, with settings in it".to_owned())),
                (Place::Setting(setting), value) => {
                    let Some(value) = Self::text(value) else {
                        exn::bail!(wrong(format!("one value goes here, and no {}", value.type_str())));
                    };
                    Line::takes(setting, OsStr::new(&value)).map_err(wrong)?;
                    values.push((setting.get_id().clone(), value));
                }
                (Place::Nothing(near), _) => {
                    let quoted = || "in quotes, a dot is part of the word".to_owned();
                    let dotted = word.get_ref().contains(Line::DOT).then(quoted);
                    let at = self.at(word.span(), dotted.or_else(|| near.question()).unwrap_or_default());
                    exn::bail!(Mistake::Setting { key: key(), at });
                }
            }
        }
        Ok(())
    }

    /// One value as it would be given to a flag.
    fn text(value: &DeValue<'_>) -> Option<String> {
        match value {
            DeValue::String(text) => Some(text.to_string()),
            // A number may be written in another base, which is TOML's to read.
            DeValue::Integer(number) => {
                let read = i64::from_str_radix(number.as_str(), number.radix());
                Some(read.map_or_else(|_| number.to_string(), |number| number.to_string()))
            }
            DeValue::Float(number) => Some(number.to_string()),
            DeValue::Boolean(is) => Some(is.to_string()),
            DeValue::Datetime(_) | DeValue::Array(_) | DeValue::Table(_) => None,
        }
    }

    fn at(&self, span: Range<usize>, label: String) -> Excerpt {
        Excerpt { origin: self.path.to_string(), text: self.text.clone(), span, label }
    }
}
