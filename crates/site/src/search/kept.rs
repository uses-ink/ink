use std::collections::BTreeMap;

use model::{Findable, Lang, Prose, Route, Site, TagId, Titled, Worded, Wording};
use rayon::prelude::*;

use crate::emit::{Around, Words};

/// What is left of the most bytes a search reads. Once something does not fit nothing after it does, so that what is found
/// is the newest, and not what happens to be short.
#[derive(Debug)]
pub struct Budget(Option<u64>);

impl Budget {
    /// So many bytes.
    #[must_use]
    pub fn new(most: u64) -> Self {
        Self(Some(most))
    }

    /// Whether these fit too.
    pub fn takes(&mut self, bytes: u64) -> bool {
        self.0 = self.0.and_then(|left| left.checked_sub(bytes));
        self.left()
    }

    /// Whether all has fitted so far.
    #[must_use]
    pub fn left(&self) -> bool {
        self.0.is_some()
    }
}

/// A page of the site as far as a search reads it.
struct Shown<'a> {
    route: &'a Route,
    titled: Titled,
    tags: &'a [TagId],
    /// What it says; a section may say nothing over its list.
    says: Option<&'a Prose>,
}

impl<'a> Shown<'a> {
    /// Every one that has words of the writer's own: the home page if it opens with some, each section, which has a name, and
    /// each writing. Drafts, and all else that is no page of the site, are not among them.
    fn all(site: &'a Site) -> Vec<Self> {
        let titled =
            |title: &str, date, lang: &Option<Lang>| Titled { title: title.to_owned(), date, lang: lang.clone() };
        let (home, settings) = (&site.home, &site.settings);
        let route = home.posts.leaves.first().map(|leaf| &leaf.route);
        let title = home.title.as_ref().unwrap_or(&settings.title);
        let home = route.zip(home.intro.as_deref()).map(|(route, intro)| Self {
            route,
            titled: titled(title, None, &settings.lang),
            tags: &[],
            says: Some(intro),
        });
        let sections = site.sections.iter().map(|section| Self {
            route: &section.route,
            titled: titled(&section.title, None, &section.lang),
            tags: &[],
            says: section.intro.as_deref(),
        });
        let writings = site.writings.iter().map(|writing| Self {
            route: &writing.route,
            titled: titled(&writing.title, writing.date(), &writing.lang),
            tags: &writing.tags,
            says: Some(&writing.doc),
        });
        home.into_iter().chain(sections).chain(writings).collect()
    }

    /// What stands over its text: its title, then its day as the page has it, and its tags.
    fn head(&self, site: &Site) -> Wording {
        let words = Words::of(self.titled.lang.as_ref());
        let day = self.titled.date.map(|date| words.day(date));
        let tags = self.tags.iter().filter_map(|id| site.tags.get(id.0)).map(|tag| tag.name.as_str());
        let under: Vec<&str> = day.iter().map(String::as_str).chain(tags).collect();
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ") + "\n";
        [line(&self.titled.title), line(&under.join(" "))].concat().into()
    }
}

/// The words of a site, for who searches it.
pub struct Kept;

impl Kept {
    /// How many texts are made plain before their size is looked at.
    const ONCE: usize = 256;

    /// Those of its pages. What stands over the texts takes of `most` bytes first, then the texts, the newest first.
    pub fn of(site: &Site, most: u64) -> Findable {
        let worded = |page: Shown<'_>| Worded { head: page.head(site), titled: page.titled, body: None };
        let heads = Shown::all(site).into_par_iter().map(|page| (page.route, page.says, worded(page)));
        let mut heads: Vec<(&Route, Option<&Prose>, Worded)> = heads.collect();
        heads.sort_by(|(_, _, one), (_, _, other)| one.titled.age().cmp(&other.titled.age()));
        let mut budget = Budget::new(most);
        heads.retain(|(_, _, page)| budget.takes(page.head.plain().len() as u64));
        let mut pages = BTreeMap::new();
        for some in heads.chunks_mut(Self::ONCE) {
            if budget.left() {
                some.par_iter_mut().for_each(|(_, says, page)| page.body = says.map(Prose::wording));
            }
            for (route, _, page) in some {
                page.body.take_if(|body| !budget.takes(body.plain().len() as u64));
                pages.insert((*route).clone(), page.clone());
            }
        }
        Findable { masthead: Around::from(site).into(), pages }
    }
}
