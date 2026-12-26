use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::Arc;

use jiff::civil::Date;
use model::{Findable, Site, Titled, Worded, Wording, Writing};
use rayon::prelude::*;

use crate::emit::{Around, Words};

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

    /// Those of its pages, the newest first until the texts are `most` bytes; of the others there is only what stands over
    /// their text.
    pub fn of(site: &Site, most: u64) -> Findable {
        let mut writings: Vec<&Writing> = site.writings.iter().collect();
        writings.sort_by_key(|writing| (Reverse(writing.date()), &writing.title));
        let (mut left, mut pages) = (Some(most), BTreeMap::new());
        for some in writings.chunks(Self::ONCE) {
            let read = left.is_some();
            let worded =
                some.par_iter().map(|writing| (Self::head(site, writing), read.then(|| writing.doc.wording())));
            let worded: Vec<(Wording, Option<Arc<Wording>>)> = worded.collect();
            for (writing, (head, body)) in some.iter().zip(worded) {
                let bytes = body.as_ref().map_or(0, |body| body.plain().len()).saturating_add(head.plain().len());
                left = left.and_then(|left| left.checked_sub(u64::try_from(bytes).ok()?));
                let titled = Titled { title: writing.title.clone(), date: writing.date(), lang: writing.lang.clone() };
                pages.insert(writing.route.clone(), Worded { titled, head, body: body.filter(|_| left.is_some()) });
            }
        }
        Findable { masthead: Around::from(site).into(), pages }
    }
}
