//! The files ink gives a meaning, one of each kind to a folder.

use std::sync::Arc;

use model::{Fate, Kind, Over, Path, Problem, Report, Special};

use super::{Found, Specials};
use crate::assemble::known::Known;
use crate::assemble::shown::Raw;
use crate::assemble::text::{Given, Role, Text};
use crate::css::Css;
use crate::error::Error;
use crate::markdown::Reader;
use crate::settings::{File, Section};

impl<'a> Found<'a> {
    /// Reads the best file of each group and says of the others that they are not used.
    pub(super) fn specials(
        &mut self,
        groups: Specials<'a>,
        reader: Reader<'_>,
        mut known: Option<&mut Known>,
        report: &mut Report,
    ) -> exn::Result<(), Error> {
        for ((special, _), files) in groups {
            let mut used: Option<&Path> = None;
            for ((_, path), blob) in files {
                if let Some(by) = used {
                    report.leave(path, Problem::FileTwice(by.clone()), Vec::new());
                    self.unread.push(Raw { path, bytes: &blob.bytes });
                    continue;
                }
                let reader = self.typed(path, reader);
                match Self::text(blob, reader) {
                    Ok(text) => {
                        let given = |role| Given { path, hash: blob.hash, text: &text, role };
                        if self.special(special, given, reader, known.as_deref_mut(), report)? {
                            used = Some(path);
                        } else {
                            self.unread.push(Raw { path, bytes: &blob.bytes });
                        }
                    }
                    Err(problem) if Special::rules(path) => exn::bail!(Error::SettingsUnread(problem)),
                    Err(problem) => {
                        report.leave(path, problem, Vec::new());
                        self.unread.push(Raw { path, bytes: &blob.bytes });
                    }
                }
            }
        }
        Ok(())
    }

    /// Reads a file that is no post or page.
    fn given(given: Given<'_>, reader: Reader<'_>, known: Option<&mut Known>, report: &mut Report) -> Option<Text> {
        let path = given.path;
        let file = given.read(reader, known.as_deref());
        if let Some(known) = known {
            known.keep(path, file.clone());
        }
        Text::new(path, None, file, report)
    }

    /// The reader for the file at `path`, whose formulas are in the language the nearest folder around it names, or else
    /// the site. The settings of all folders are read before.
    pub(super) fn typed<'r>(&self, path: &Path, reader: Reader<'r>) -> Reader<'r> {
        let mut folders = std::iter::successors(path.parent(), Path::parent);
        let said = folders.find_map(|folder| self.opening.settings.get(&folder)?.1.math);
        said.or_else(|| self.root.as_ref()?.2.math()).map_or(reader, |math| reader.typed(math))
    }

    /// Takes a file ink gives a meaning; whether it is used, or is a draft that leaves room for another.
    fn special<'t>(
        &mut self,
        special: Special,
        given: impl Fn(Role) -> Given<'t>,
        reader: Reader<'_>,
        known: Option<&mut Known>,
        report: &mut Report,
    ) -> exn::Result<bool, Error> {
        let Given { path, text, .. } = given(Role::Readme);
        let big = (special == Special::Settings && text.len() > reader.front)
            .then_some(Problem::FrontBig(Over { size: text.len().into(), limit: reader.front.into() }));
        match (special, path.parent()) {
            (Special::Settings, folder) if let Some(problem) = big => {
                if folder.is_none() {
                    return Err(exn::Exn::new(Error::Wordy { limit: reader.front.into() }));
                }
                report.leave(path, problem, Vec::new());
                return Ok(false);
            }
            (Special::Readme, folder) => {
                let Some(readme) = Self::given(given(Role::Readme), reader, known, report) else {
                    return Ok(false);
                };
                if let Some(folder) = folder {
                    self.opening.readmes.insert(folder, readme);
                } else {
                    self.home = Some(readme.settle(Fate::Used(Kind::Home), report));
                }
            }
            (Special::Footer, _) => {
                let footer = Self::given(given(Role::Footer), reader, known, report);
                self.footer = footer.map(|footer| footer.settle(Fate::Used(Kind::Footer), report));
                return Ok(self.footer.is_some());
            }
            (Special::Lost, _) => {
                let lost = Self::given(given(Role::Lost), reader, known, report);
                self.lost = lost.map(|lost| lost.settle(Fate::Used(Kind::Lost), report));
                return Ok(self.lost.is_some());
            }
            (Special::Style, _) => {
                report.add(path, Fate::Used(Kind::Style), Css::notes(text));
                self.style = Some((path.clone(), Arc::from(text)));
            }
            (Special::Settings, None) => {
                let file = File::parse(text).map_err(|fault| Error::Settings { at: fault.excerpt(path, text) })?;
                let line = report.add(path, Fate::Used(Kind::Settings), Vec::new());
                self.root = Some((path.clone(), line, file));
            }
            (Special::Settings, Some(folder)) => {
                let (section, notes) = Section::parse(text);
                self.opening.settings.insert(folder, (path.clone(), section, notes));
            }
        }
        Ok(true)
    }
}
