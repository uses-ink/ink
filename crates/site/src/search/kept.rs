use std::collections::BTreeMap;

use jiff::civil::Date;
use model::{Findable, Site, Titled, Worded, Wording, Writing};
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

/// The words of a site, for who searches it. Drafts, and all else that is no page of the site, are not among them.
pub struct Kept;

impl Kept {
    /// How many texts are made plain before their size is looked at.
    const ONCE: usize = 256;

    /// What stands over the text of a writing: its title, then its day as the page has it, and its tags.
    fn head(site: &Site, writing: &Writing) -> Wording {
        let words = Words::of(writing.lang.as_ref());
        let day = writing.date().map(|date: Date| words.day(date));
        let tags = writing.tags.iter().filter_map(|id| site.tags.get(id.0)).map(|tag| tag.name.as_str());
        let under: Vec<&str> = day.iter().map(String::as_str).chain(tags).collect();
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ") + "\n";
        [line(&writing.title), line(&under.join(" "))].concat().into()
    }

    /// Those of its pages. What stands over the texts takes of `most` bytes first, then the texts, the newest first.
    pub fn of(site: &Site, most: u64) -> Findable {
        let worded = |writing: &Writing| {
            let titled = Titled { title: writing.title.clone(), date: writing.date(), lang: writing.lang.clone() };
            Worded { titled, head: Self::head(site, writing), body: None }
        };
        let heads = site.writings.par_iter().map(|writing| (writing, worded(writing)));
        let mut heads: Vec<(&Writing, Worded)> = heads.collect();
        heads.sort_by(|(_, one), (_, other)| one.titled.age().cmp(&other.titled.age()));
        let mut budget = Budget::new(most);
        heads.retain(|(_, page)| budget.takes(page.head.plain().len() as u64));
        let mut pages = BTreeMap::new();
        for some in heads.chunks_mut(Self::ONCE) {
            if budget.left() {
                some.par_iter_mut().for_each(|(writing, page)| page.body = Some(writing.doc.wording()));
            }
            for (writing, page) in some {
                page.body.take_if(|body| !budget.takes(body.plain().len() as u64));
                pages.insert(writing.route.clone(), page.clone());
            }
        }
        Findable { masthead: Around::from(site).into(), pages }
    }
}
