use std::ops::Deref;
use std::sync::Arc;

use model::{Diagnostic, Fate, FileId, Hash, Key, Path, Problem, Prose, Recall, Reference, Report, Route};

use super::found::Credentials;
use super::known::{File, Known, Outcome};
use super::link::Links;
use super::said::{Chosen, Said, Target};
use super::shown::Mention;
use crate::front::{Front, Rules};
use crate::markdown::{Reader, Spot, Title};

/// One markdown file on its way to the site. `S` is how far it is: with the notes gathered so far while its fate is open,
/// with its line of the report once that is settled.
pub struct Text<S = Vec<Diagnostic>> {
    said: Arc<Said>,
    state: S,
}

/// A markdown file to read.
pub struct Given<'a> {
    /// Where it is.
    pub path: &'a Path,
    /// The hash of its bytes.
    pub hash: Hash,
    /// What it holds.
    pub text: &'a str,
    /// What it is for.
    pub role: Role,
}

/// What a markdown file is for, which says what its front matter may set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// A post or page.
    Writing,
    /// A readme, which opens the home page or a section.
    Readme,
    /// The footer, which has no title of its own: a heading that opens it stays.
    Footer,
    /// What the page for lost addresses says.
    Lost,
}

impl Role {
    /// The keys its front matter may have.
    fn keys(self) -> &'static [Key] {
        match self {
            Self::Writing => Key::WRITING,
            Self::Readme => Key::README,
            Self::Footer => Key::FOOTER,
            Self::Lost => Key::LOST,
        }
    }
}

impl<S> Deref for Text<S> {
    type Target = Said;

    fn deref(&self) -> &Said {
        &self.said
    }
}

impl Text {
    /// What was read of the file at `path`, whose name is `odd`; `None`, its line written, when it is a draft or may be one.
    pub fn new(path: &Path, odd: Option<Problem>, file: File, report: &mut Report) -> Option<Self> {
        let state: Vec<Diagnostic> = odd.into_iter().map(Diagnostic::from).chain(file.notes).collect();
        match file.outcome {
            Outcome::Said(said) => Some(Self { said, state }),
            Outcome::Left(fate) => {
                report.add(path, fate, state);
                None
            }
        }
    }

    /// Notes a problem at a place of its front matter before its fate is settled.
    pub fn note(&mut self, spot: Spot, problem: Problem) {
        self.state.push(spot.note(problem));
    }

    /// Adds a note about it as a whole.
    pub fn add(&mut self, problem: Problem) {
        self.state.push(problem.into());
    }

    /// Writes its line of the report.
    pub fn settle(self, fate: Fate, report: &mut Report) -> Text<FileId> {
        Text { state: report.add(&self.said.path, fate, self.state), said: self.said }
    }

    /// Leaves it out of the site.
    pub fn leave(self, problem: Problem, report: &mut Report) {
        report.leave(&self.said.path, problem, self.state);
    }
}

/// A text and what its links lead to.
pub struct Resolved {
    said: Arc<Said>,
    targets: Vec<Target>,
}

impl Resolved {
    /// Its body with its links in place.
    pub fn prose(self) -> Arc<Prose> {
        self.said.resolved(self.targets)
    }
}

impl Text<FileId> {
    /// Its line of the report.
    pub fn line(&self) -> FileId {
        self.state
    }

    /// What its links lead to and the route of the picture it chose, those that lead nowhere noted.
    pub fn resolve(self, links: &Links, report: &mut Report) -> (Resolved, Option<Route>) {
        let (targets, notes) = links.resolve(&self);
        let image = self.image.as_ref().and_then(|image| {
            let spot = image.written.spot;
            links.image(&self.path, image).map_err(|problem| report.note(self.state, [spot.note(problem)])).ok()
        });
        report.note(self.state, notes);
        (Resolved { said: self.said, targets }, image)
    }
}

impl Given<'_> {
    /// Reads it, unless it is `known`.
    pub fn read(self, reader: Reader<'_>, known: Option<&Known>) -> File {
        let (hash, notation) = (self.hash, reader.markdown.notation);
        known.and_then(|known| known.find(self.path, hash, notation)).unwrap_or_else(|| {
            let (outcome, notes) = self.outcome(reader, known.map(|_| Recall::default()));
            File { hash, notation, outcome, notes }
        })
    }

    /// What it says, and what there is to note of it; `prose` when that is kept.
    fn outcome(self, reader: Reader<'_>, prose: Option<Recall<Vec<Target>, Arc<Prose>>>) -> (Outcome, Vec<Diagnostic>) {
        let Self { path, text, role, .. } = self;
        let split = Front::split(text, Rules { limit: reader.front, used: role.keys() });
        let front = match split.front {
            Ok(front) => front,
            Err(note) => return (Outcome::Left(Fate::Skipped(note.code())), vec![note]),
        };
        let mut notes = front.notes;
        notes.extend(Credentials::notes(text));
        // Only a writing is a page of its own, to be looked at alone.
        if front.draft && role != Role::Writing {
            return (Outcome::Left(Fate::Draft(None)), notes);
        }
        let image = front.image.map(|written| {
            let to = match reader.address.read(path, &written.value) {
                Ok(Reference::Local(to)) => Some(to),
                _ => None,
            };
            Chosen { written, to }
        });
        let title = match (role, front.title.as_deref()) {
            (Role::Footer, _) => Title::None,
            (_, Some(given)) => Title::Given(given),
            (_, None) => Title::Opening,
        };
        let reader = front.math.map_or(reader, |math| reader.typed(math));
        let read = reader.read(path, split.body, split.line, title);
        notes.extend(read.notes);
        let anchors = Arc::new(read.doc.anchors().cloned().collect());
        let mut refs = Vec::new();
        let doc = read.doc.map(|target| refs.push(target));
        let mentions = Mention::all(&refs, reader.address);
        let said = Said {
            path: path.clone(),
            draft: front.draft,
            title: front.title.or(read.title),
            date: front.date,
            updated: front.updated,
            description: front.description,
            look: front.look,
            lang: front.lang,
            tags: front.tags,
            aliases: front.aliases,
            image,
            contents: front.contents,
            series: front.series,
            doc,
            refs,
            mentions,
            anchors,
            prose,
        };
        (Outcome::Said(Arc::new(said)), notes)
    }
}
