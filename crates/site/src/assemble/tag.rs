use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use model::{FileId, Holder, Media, Problem, Report, Route, Slug, TagId, WritingId, composed};

use super::outputs::{Outputs, Refused};
use super::writing::Placed;
use crate::markdown::Spot;

/// The tags of a site, by name.
pub struct Tags {
    /// Each of them.
    pub list: Vec<Tag>,
    /// Where all are listed; `None` without a tag that has a page, or when the writer has a page there.
    pub index: Option<Route>,
}

/// One tag, whichever way it was spelled.
pub struct Tag {
    /// The spelling most used.
    pub name: String,
    /// Its page, unless something else has the address.
    pub route: Option<Route>,
    /// The writings that have it.
    pub ids: BTreeSet<WritingId>,
}

/// One tag as it was typed.
struct Use<'a> {
    word: &'a str,
    by: WritingId,
    line: FileId,
    spot: &'a Spot,
}

impl Tags {
    /// Reads the tags of all writings and takes an address for each. `Rust` and `rust` are one tag.
    pub fn take(placed: &[Placed], outputs: &mut Outputs, report: &mut Report) -> Self {
        let mut found: BTreeMap<String, Vec<Use<'_>>> = BTreeMap::new();
        for (n, writing) in placed.iter().enumerate() {
            for tag in &writing.text.tags {
                let one = Use { word: tag.value.trim(), by: WritingId(n), line: writing.text.line(), spot: &tag.spot };
                found.entry(Self::folded(one.word)).or_default().push(one);
            }
        }
        let list: Vec<Tag> = found.into_values().map(|uses| Tag::of(&uses, outputs, report)).collect();
        let index = list.iter().any(|tag| tag.route.is_some()).then(Route::tags);
        let index = index.filter(|route| outputs.take(route, Media::Html, Holder::Ink(route.clone())).is_ok());
        Self { list, index }
    }

    /// A word without its capitals and with its accents composed, letter by letter as in an address: `str` spells a last sigma its own way.
    pub fn folded(word: &str) -> String {
        composed(word).chars().flat_map(char::to_lowercase).map(|c| if c == 'ς' { 'σ' } else { c }).collect()
    }

    /// The tags of each writing that has any, by name.
    pub fn each(&self) -> BTreeMap<WritingId, Vec<TagId>> {
        let mut each: BTreeMap<WritingId, Vec<TagId>> = BTreeMap::new();
        for (n, tag) in self.list.iter().enumerate() {
            for id in &tag.ids {
                each.entry(*id).or_default().push(TagId(n));
            }
        }
        each
    }
}

impl Tag {
    fn of(uses: &[Use<'_>], outputs: &mut Outputs, report: &mut Report) -> Self {
        let mut spellings: BTreeMap<&str, usize> = BTreeMap::new();
        for one in uses {
            *spellings.entry(one.word).or_default() += 1;
        }
        let most = spellings.into_iter().max_by_key(|(word, count)| (*count, Reverse(*word)));
        let name = most.map_or_else(String::new, |(word, _)| word.to_owned());
        let route = Self::route(&name, outputs)
            .map_err(|problem| {
                for one in uses {
                    report.note(one.line, [one.spot.note(problem.clone())]);
                }
            })
            .ok();
        Self { name, route, ids: uses.iter().map(|one| one.by).collect() }
    }

    fn route(name: &str, outputs: &mut Outputs) -> Result<Route, Problem> {
        let slug: Slug = name.parse().map_err(|_| Problem::NameEmpty { name: name.to_owned() })?;
        let route = Route::tag(&slug);
        outputs.take(&route, Media::Html, Holder::Tag(name.to_owned())).map_err(|refused| match refused {
            Refused::Taken(by) => Problem::TagTaken(name.to_owned(), by),
            Refused::Long(_) => refused.into(),
        })?;
        Ok(route)
    }
}
