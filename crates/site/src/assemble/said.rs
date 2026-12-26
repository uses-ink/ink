use std::collections::BTreeSet;
use std::sync::Arc;

use jiff::civil::Date;
use model::{Anchor, Called, Doc, Lang, Link, Local, Look, Path, Prose, Recall, Turn};

use super::shown::Mention;
use crate::markdown::Ref;
use crate::table::Typed;

/// What one markdown file says by itself, whatever else is on the site: its front matter and its body, whose links are
/// not yet resolved.
#[derive(Debug)]
pub struct Said {
    /// The file.
    pub path: Path,
    /// Whether it is a draft.
    pub draft: bool,
    /// Its title, from front matter or its first heading.
    pub title: Option<String>,
    /// The date its front matter gives.
    pub date: Option<Date>,
    /// The day its front matter says it last changed.
    pub updated: Option<Date>,
    /// One sentence about it.
    pub description: Option<String>,
    /// The look it asks for.
    pub look: Option<Look>,
    /// The language it says it is in.
    pub lang: Option<Lang>,
    /// Its tags.
    pub tags: Vec<Typed<String>>,
    /// Old routes that lead to it, as written.
    pub aliases: Vec<Typed<String>>,
    /// The picture it chose for links to it.
    pub image: Option<Chosen>,
    /// Whether it opens with a list of its headings, if it says.
    pub contents: Option<bool>,
    /// The series it is a part of.
    pub series: Option<String>,
    /// Its body, each link a gap.
    pub doc: Doc<()>,
    /// What each link of it points at, in reading order.
    pub refs: Vec<Ref>,
    /// What of that may be a file of the folder.
    pub mentions: Vec<Mention>,
    /// The anchors of its headings.
    pub anchors: Arc<BTreeSet<Anchor>>,
    /// The body with its links as they were last resolved, when another build may ask.
    pub prose: Option<Recall<Vec<Target>, Arc<Prose>>>,
}

/// A picture named in front matter.
#[derive(Debug)]
pub struct Chosen {
    /// Its name, as written.
    pub written: Typed<String>,
    /// What of this site that names, if anything.
    pub to: Option<Local>,
}

/// Where a link leads, and what it is called when it says nothing itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub link: Link,
    pub name: Option<Called>,
}

/// Fills the gaps of a body with these, in reading order.
struct Fill<I> {
    targets: I,
    /// That of the last one.
    name: Option<Called>,
}

impl<I: Iterator<Item = Target>, N> Turn<(), N> for Fill<I> {
    type Target = Link;
    type Note = N;

    fn target(&mut self, (): ()) -> Link {
        let Some(Target { link, name }) = self.targets.next() else { return Link::Gone };
        self.name = name;
        link
    }

    fn name(&mut self) -> Option<Called> {
        self.name.take()
    }

    fn note(&mut self, note: N) -> N {
        note
    }
}

impl Said {
    /// Its body with these links in the gaps.
    pub fn resolved(self: Arc<Self>, targets: Vec<Target>) -> Arc<Prose> {
        if let Some(recall) = &self.prose {
            return recall.of(targets, |targets| Arc::new(Self::filled(self.doc.clone(), targets.clone()).lasting()));
        }
        let doc = Arc::try_unwrap(self).map_or_else(|held| held.doc.clone(), |own| own.doc);
        Arc::new(Self::filled(doc, targets))
    }

    fn filled(doc: Doc<()>, targets: Vec<Target>) -> Prose {
        doc.turned(&mut Fill { targets: targets.into_iter(), name: None }).into()
    }
}
