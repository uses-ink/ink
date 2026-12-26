//! What `unlinked` puts on the site, whatever links to it.

use std::collections::BTreeSet;

use model::{Diagnostic, Near, Path, Place, Problem, Unopened};

use super::{Audience, On, Shown};
use crate::classify::Class;
use crate::table::Typed;

impl Shown<'_> {
    /// Gives everyone what each of these names, a file, or all in a folder or `/` that no draft has to itself, and says
    /// of each name that gives nothing why. `sent` is every file of the folder, and `kept` says what a text that is not on
    /// the site yet, or could not be read, has to itself.
    pub fn open(
        &mut self,
        names: &[Typed<String>],
        sent: &BTreeSet<Path>,
        kept: impl Fn(&Path) -> bool,
    ) -> Vec<Diagnostic> {
        let mut notes = Vec::new();
        for Typed { value: written, spot } in names {
            let problem = |why| spot.note(Problem::Unlinked(written.clone(), why));
            let missing = || Unopened::Missing(Near::of(written, sent));
            // Only `/` itself is all of it: an empty name, or one that climbs back to the top, is a slip.
            let Some(place) = Place::typed(written).ok().filter(|place| *place != Place::Root || written == "/") else {
                notes.push(problem(missing()));
                continue;
            };
            let taken = |path: &Path| match &place {
                Place::Root => true,
                Place::At(at) => {
                    path == at || path.as_str().strip_prefix(at.as_str()).is_some_and(|rest| rest.starts_with('/'))
                }
            };
            // The very file that is named is for everyone, whoever shows it.
            if let Place::At(at) = &place {
                self.add(at, On::Everyone);
            }
            let lights = self.lights();
            let within: Vec<_> = self.by.keys().copied().filter(|path| taken(path)).collect();
            for path in &within {
                // What only drafts show stays with them: a folder or `/` was not named for its sake.
                let free =
                    matches!(self.audience(path), Audience::Nobody) && !self.drafted(path) && !lights.contains(*path);
                if free && !kept(path) && !Self::light(path).is_some_and(|light| kept(&light)) {
                    self.add(path, On::Everyone);
                }
            }
            // A folder may well hold nothing of the sort yet.
            let why = match &place {
                _ if !within.is_empty() => continue,
                Place::Root => continue,
                Place::At(at) if at.is_private() => Unopened::Private,
                Place::At(at) if sent.contains(at) && matches!(Class::of(at), Ok(Class::Writing(_))) => Unopened::Page,
                Place::At(at) if sent.contains(at) => Unopened::Kind,
                Place::At(_) if sent.iter().any(taken) => continue,
                Place::At(_) => missing(),
            };
            notes.push(problem(why));
        }
        notes
    }

    /// The pictures whose own for the dark only drafts show: it would be on the site with them.
    fn lights(&self) -> BTreeSet<Path> {
        let drafts = self.by.iter().filter(|(_, audience)| matches!(audience, Audience::Drafts(_)));
        drafts.filter_map(|(dark, _)| Self::light(dark)).collect()
    }

    /// Whether only drafts show it, or the picture it stands in for in the dark.
    fn drafted(&self, path: &Path) -> bool {
        let shown = match self.audience(path) {
            Audience::Nobody => Self::light(path).map(|light| self.audience(&light)),
            audience => Some(audience),
        };
        matches!(shown, Some(Audience::Drafts(_)))
    }
}
