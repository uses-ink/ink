use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use model::{Form, Holder, Leaf, List, Media, Problem, Report, Route, SectionId, WritingId};

use super::outputs::{Outputs, Refused};
use super::section::Sections;
use super::tag::Tags;
use super::writing::Placed;

/// The lists of a site, made before its links are resolved: each of their pages may be linked to.
pub struct Lists {
    /// Every post, whatever folder it is in.
    pub home: List,
    /// That of each section, in their order.
    pub sections: Vec<List>,
    /// That of each tag, in their order; `None` for one without a page.
    pub tags: Vec<Option<List>>,
}

impl Lists {
    /// Makes them all.
    pub fn make(
        placed: &[Placed],
        sections: &Sections,
        tags: &Tags,
        mut maker: Maker<'_>,
        report: &mut Report,
    ) -> Self {
        let mut members: BTreeMap<Option<SectionId>, Vec<WritingId>> = BTreeMap::new();
        for (n, writing) in placed.iter().enumerate() {
            let section = writing.text.path.parent().and_then(|folder| sections.id(&folder));
            let post = matches!(writing.form, Form::Post(_));
            let lists = [section.map(Some), post.then_some(None)];
            for list in lists.into_iter().flatten() {
                members.entry(list).or_default().push(WritingId(n));
            }
        }
        let mut of = |section| members.remove(&section).unwrap_or_default();
        let listed =
            sections.iter().enumerate().map(|(n, section)| maker.list(&section.route, of(Some(SectionId(n))), report));
        let listed = listed.collect();
        let home = maker.list(&Route::home(), of(None), report);
        let tags = tags
            .list
            .iter()
            .map(|tag| tag.route.as_ref().map(|route| maker.list(route, tag.ids.iter().copied().collect(), report)));
        Self { home, sections: listed, tags: tags.collect() }
    }

    /// The address of every page of every list.
    pub fn routes(&self) -> impl Iterator<Item = &Route> {
        let lists = self.sections.iter().chain([&self.home]).chain(self.tags.iter().flatten());
        lists.flat_map(|list| list.leaves.iter().map(|leaf| &leaf.route))
    }
}

/// Makes one list after the other.
pub struct Maker<'a> {
    /// What they list.
    pub writings: &'a [Placed],
    /// The most writings on one page.
    pub most: NonZeroUsize,
    /// Where their pages take an address.
    pub outputs: &'a mut Outputs,
}

impl Maker<'_> {
    /// The list at `route`: dated writings newest first, then the rest by title. One that is long goes on at
    /// `page/2/`, unless a file has one of those addresses: then it stays whole, which is noted on that file.
    fn list(&mut self, route: &Route, mut ids: Vec<WritingId>, report: &mut Report) -> List {
        ids.sort_by_key(|id| {
            let writing = self.writings.get(id.0);
            (Reverse(writing.and_then(|writing| writing.form.date())), writing.map(|writing| writing.title.as_str()))
        });
        let first = std::iter::once(route.clone());
        let next = (2..=ids.len().div_ceil(self.most.get())).map(|n| route.leaf(n));
        let routes: Vec<Route> = first.chain(next).collect();
        for next in routes.iter().skip(1) {
            if let Err(refused) = self.outputs.take(next, Media::Html, Holder::Ink(next.clone())) {
                if let Refused::Taken(Holder::File(path)) = refused
                    && let Some(line) = report.line(&path)
                {
                    report.note(line, [Problem::ListTaken(next.clone()).into()]);
                }
                return List { leaves: vec![Leaf { route: route.clone(), ids }] };
            }
        }
        // There is a page even when there is nothing to put on it.
        let mut chunks = ids.chunks(self.most.get()).map(<[_]>::to_vec);
        let leaves = routes.into_iter().map(|route| Leaf { route, ids: chunks.next().unwrap_or_default() });
        List { leaves: leaves.collect() }
    }
}
