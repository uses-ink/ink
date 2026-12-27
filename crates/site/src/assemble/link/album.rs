//! The pictures of a folder that a text shows with one line.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use model::{Guess, Href, Link, Local, Near, Off, Path, Picture, Place, Problem, Route};

use super::Links;
use crate::assemble::said::Said;
use crate::classify::Class;
use crate::markdown::Ref;

/// The pictures that lie in each folder, by name; those right in the site are in `None`. One that stands in for another in the
/// dark comes with that one.
pub struct Albums(BTreeMap<Option<Path>, Vec<Path>>);

impl Albums {
    pub fn of(pictures: &[Picture]) -> Self {
        let sent: BTreeSet<&Path> = pictures.iter().map(|picture| &picture.source).collect();
        let mut albums: BTreeMap<_, Vec<Path>> = BTreeMap::new();
        for path in sent.iter().filter(|path| Class::light(path).is_none_or(|light| !sent.contains(&light))) {
            albums.entry(path.parent()).or_default().push((*path).clone());
        }
        for album in albums.values_mut() {
            album.sort_by_cached_key(|path| (Self::order(path.stem()), path.name().to_owned()));
        }
        Self(albums)
    }

    /// What a name is sorted by: `2.jpg` comes before `10.jpg`, as whoever counts them has it. Each number is as long as it
    /// is without the zeros it starts with, then what it says.
    fn order(name: &str) -> Vec<(String, usize, String)> {
        let (mut parts, mut rest) = (Vec::new(), name);
        while !rest.is_empty() {
            let digit = |letter: char| letter.is_ascii_digit();
            let (words, from) = rest.split_at(rest.find(digit).unwrap_or(rest.len()));
            let (number, left) = from.split_at(from.find(|letter| !digit(letter)).unwrap_or(from.len()));
            let number = number.trim_start_matches('0');
            parts.push((words.to_lowercase(), number.len(), number.to_owned()));
            rest = left;
        }
        parts
    }
}

/// What a text has shown already, so that nothing comes twice.
#[derive(Default)]
pub struct Drawn {
    alone: BTreeSet<Route>,
    folders: BTreeSet<Option<Path>>,
}

impl Links {
    /// The pictures a text with an album shows by themselves, which do not come again with their folder.
    pub(super) fn apart(&self, text: &Said) -> Drawn {
        if !text.refs.iter().any(|target| matches!(target, Ref::Album { .. })) {
            return Drawn::default();
        }
        let shown = text.refs.iter().filter_map(|target| match target {
            Ref::Local { to, shown: true, .. } => self.find(&text.path, to),
            _ => None,
        });
        Drawn { alone: shown.collect(), folders: BTreeSet::new() }
    }

    /// The pictures in `folder` that the text at `from` has not shown yet, which are shown from here on.
    ///
    /// # Errors
    /// Why there is none: it is not `lone` on its line, or has none to show.
    pub(super) fn album(
        &self,
        from: &Path,
        (folder, lone): (&Local, bool),
        written: &str,
        shown: &mut Drawn,
    ) -> Result<Link, Problem> {
        if !lone {
            return Err(Problem::PictureLine(written.to_owned()));
        }
        let missing = |near| Problem::LinkMissing(Guess { written: written.to_owned(), near });
        let at = match folder.place.as_ref() {
            Some(Place::At(path)) => Some(path.clone()),
            Some(Place::Root) => None,
            None => return Err(missing(Near::default())),
        };
        if shown.folders.contains(&at) {
            return Ok(Link::Album(Vec::new()));
        }
        let there = self.albums.0.get(&at).into_iter().flatten();
        let routes = there.filter_map(|path| {
            let to = Local { place: Some(Place::At(path.clone())), page: false, anchor: None };
            self.find(from, &to)
        });
        let routes: Vec<Route> = routes.collect();
        if !routes.is_empty() {
            shown.folders.insert(at);
            return Ok(Link::Album(routes.into_iter().filter(|route| shown.alone.insert(route.clone())).collect()));
        }
        let Some(at) = at else { return Err(Problem::PictureNone(written.to_owned())) };
        let inside = format!("{at}/");
        let after = (Bound::Included(inside.as_str()), Bound::Unbounded);
        let off = self.off.range::<str, _>(after).next().map(|(path, _)| path);
        let on = self.routes.range::<str, _>(after).next().map(|(path, _)| path);
        Err(if !off.into_iter().chain(on).any(|path| path.as_str().starts_with(&inside)) {
            missing(self.folder(from, &at))
        } else if at.parts().any(|part| part.starts_with('_')) {
            Problem::LinkSkipped { link: written.to_owned(), off: Off::Private }
        } else {
            Problem::PictureNone(written.to_owned())
        })
    }

    /// The folder with pictures `typed` was probably meant to be, as written in `from`.
    fn folder(&self, from: &Path, typed: &Path) -> Near {
        if !self.guess() {
            return Near::default();
        }
        let folders = self.albums.0.keys().flatten();
        Near::nearest(folders.filter_map(|path| {
            let moved = usize::from(path.parent() != typed.parent());
            Some((Near::far(typed.name(), path.name())? + moved, format!("{}/", Href::between(from, path).typed())))
        }))
    }
}
