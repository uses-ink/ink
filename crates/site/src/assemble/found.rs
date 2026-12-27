use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use model::{Code, Fate, FileId, Name, Path, Problem, Rank, Report, Special};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use super::known::Known;
use super::section::Opening;
use super::shown::Raw;
use super::text::{Given, Role, Text};
use super::writing::Pending;
use crate::classify::Class;
use crate::error::Error;
use crate::markdown::Reader;
use crate::scan::{Blob, Tree};
use crate::settings::File;

mod credentials;
mod decode;
mod key;
mod sent;
mod special;

pub use credentials::Credentials;
pub use key::Key;
pub use sent::Sent;

/// What a folder holds, each file read as what its name says it is, before anything has an address.
#[derive(Default)]
pub struct Found<'a> {
    /// What sections are opened and set by.
    pub opening: Opening,
    /// Posts and pages, in the order they pick their address.
    pub writings: Vec<Pending>,
    /// Drafts that get an address.
    pub drafts: Vec<Pending>,
    /// The root readme.
    pub home: Option<Text<FileId>>,
    /// The footer.
    pub footer: Option<Text<FileId>>,
    /// What the page for lost addresses says.
    pub lost: Option<Text<FileId>>,
    /// The writer's CSS, and the file it is.
    pub style: Option<(Path, Arc<str>)>,
    /// Pictures.
    pub pictures: Vec<Sent<'a>>,
    /// Files to take home.
    pub files: Vec<Sent<'a>>,
    /// What is in the texts that are not on the site: those left out unread, and those that are private.
    pub unread: Vec<Raw<'a>>,
    /// The root `_ink.toml`, with its line of the report.
    pub root: Option<(Path, FileId, File)>,
}

/// The files of one folder that mean the same thing to ink, best name first.
type Specials<'a> = BTreeMap<(Special, Option<Path>), BTreeMap<(Rank, &'a Path), &'a Blob>>;

impl<'a> Found<'a> {
    /// Says of a file at the top whose name is a slip from a special one, which is not there, what it may have meant. Every
    /// file has its line by then: a page gets one with its address. A stylesheet that is `named` is meant as it is called.
    pub fn slips(tree: &Tree, named: impl Fn(&Path) -> bool, report: &mut Report) {
        let top = tree.iter().filter(|(path, _)| path.depth() == 0);
        let held: BTreeSet<Special> = top.filter_map(|(path, _)| Special::of(path)).collect();
        for (path, _) in tree.iter() {
            if let Some((special, name)) = Special::meant(path).filter(|(special, _)| !held.contains(special))
                && !(special == Special::Style && named(path))
                && let Some(line) = report.line(path)
            {
                report.instead(line, Code::FileKind, Problem::FileNear(name));
            }
        }
    }

    /// Reads every file of `tree`, reporting each whose fate is known.
    ///
    /// # Errors
    /// When the root `_ink.toml` was not read or does not parse.
    pub fn read(
        tree: &'a Tree,
        reader: Reader<'_>,
        mut known: Option<&mut Known>,
        report: &mut Report,
    ) -> exn::Result<Self, Error> {
        let mut found = Self::default();
        let refused = report.files().iter().find(|file| matches!(&file.name, Name::Path(path) if Special::rules(path)));
        if let Some(note) = refused.and_then(|file| file.diagnostics.first()) {
            exn::bail!(Error::SettingsUnread(note.problem.clone()));
        }
        if let Some(known) = known.as_deref_mut() {
            known.begin(reader);
        }
        let (mut settings, mut specials) = (Specials::new(), Specials::new());
        let mut writings = Vec::new();
        let files: Vec<_> = tree.iter().map(|(path, blob)| (path, blob, Class::of(path))).collect();
        // Whatever its name: a key is never a page, and nothing to take home. What is private is served to nobody.
        let held = |(_, blob, class): &(_, &Blob, _)| !matches!(class, Ok(Class::Private)) && Key::held(&blob.bytes);
        let keys: Vec<bool> = files.par_iter().map(held).collect();
        let page = |path: &Path| path.extension().is_some_and(|end| Class::MARKDOWN.contains(&end.as_str()));
        for ((path, blob, class), key) in files.into_iter().zip(keys) {
            if key {
                report.leave(path, Problem::FileKey, Vec::new());
                found.unread.push(Raw { path, bytes: &blob.bytes });
                continue;
            }
            match class {
                Ok(Class::Private) => {
                    if page(path) {
                        found.unread.push(Raw { path, bytes: &blob.bytes });
                    }
                    if let Some(name) = Special::astray(path) {
                        report.leave(path, Problem::FileRoot(name), Vec::new());
                    } else {
                        report.add(path, Fate::Private, Vec::new());
                    }
                }
                Ok(Class::Picture(media)) => found.pictures.push(Sent { path, media, blob }),
                Ok(Class::File(media)) => found.files.push(Sent { path, media, blob }),
                Ok(Class::Special(special)) => {
                    let group = if special == Special::Settings { &mut settings } else { &mut specials };
                    let same = group.entry((special, path.parent())).or_default();
                    same.insert((special.rank(path), path), blob);
                }
                Ok(Class::Writing(named)) => writings.push((path, blob, named)),
                Err(problem) => {
                    if page(path) {
                        found.unread.push(Raw { path, bytes: &blob.bytes });
                    }
                    report.leave(path, problem, Vec::new());
                }
            }
        }
        found.specials(settings, reader, known.as_deref_mut(), report)?;
        let last = known.as_deref();
        let read = writings.par_iter().map(|(path, blob, _)| {
            let reader = found.typed(path, reader);
            let text = Self::text(blob, reader)?;
            Ok(Given { path, hash: blob.hash, text: &text, role: Role::Writing }.read(reader, last))
        });
        let read: Vec<Result<_, Problem>> = read.collect();
        for ((path, blob, named), file) in writings.into_iter().zip(read) {
            let file = match file {
                Ok(file) => file,
                Err(problem) => {
                    report.leave(path, problem, Vec::new());
                    found.unread.push(Raw { path, bytes: &blob.bytes });
                    continue;
                }
            };
            if let Some(known) = known.as_deref_mut() {
                known.keep(path, file.clone());
            }
            if let Some(text) = Text::new(path, named.odd.clone(), file, report) {
                let kind = if text.draft { &mut found.drafts } else { &mut found.writings };
                kind.push(Pending::new(named, text));
            } else {
                found.unread.push(Raw { path, bytes: &blob.bytes });
            }
        }
        found.specials(specials, reader, known.as_deref_mut(), report)?;
        if let Some(known) = known {
            known.end();
        }
        found.writings.sort_by_cached_key(Pending::rank);
        Ok(found)
    }
}
