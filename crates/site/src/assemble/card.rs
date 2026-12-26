use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use card::{Drawn, Easel, Lack, Setter, Sheet};
use model::{Card, Hash, Holder, Look, Media, Path, Preview, Problem, Prose, Report, Route, Site, Special, Want};
use rayon::prelude::*;
use store::{Shelf, Store};

use super::outputs::Outputs;

/// What draws the cards of pages that have no picture.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cards;

/// Those a build found or drew, for the next: `None` for one that cannot be drawn.
pub type Known = BTreeMap<Card, Option<Preview>>;

/// A page that has no picture.
struct Bare {
    route: Route,
    source: Path,
    card: Card,
}

impl Bare {
    /// All of them, by where they live. Those no file is there for go by the site's settings.
    fn all(site: &Site) -> Vec<Self> {
        let name = &site.settings.title;
        let bare =
            |route: &Route, source: &Path, title: &str, look: Look, image: Option<&Route>, doc: Option<&Prose>| {
                let none = site.preview(image, doc).is_none();
                none.then(|| Self { route: route.clone(), source: source.clone(), card: Card::new(title, name, look) })
            };
        let home = &site.home;
        let (title, all) = (home.title.as_ref().unwrap_or(name), Special::Settings.path());
        let front = bare(&Route::home(), &all, title, home.look, home.image.as_ref(), home.intro.as_deref());
        // A draft has none: whoever guesses its title could look for its card.
        let writings = site.writings.iter().filter_map(|page| {
            bare(&page.route, &page.source, &page.title, page.look, page.image.as_ref(), Some(&page.doc))
        });
        let sections = site.sections.iter().filter_map(|page| {
            bare(&page.route, &page.source, &page.title, page.look, page.image.as_ref(), page.intro.as_deref())
        });
        front.into_iter().chain(writings).chain(sections).collect()
    }
}

impl Cards {
    /// The most bytes of memory it takes to draw one.
    const COST: u64 = 16 << 20;

    /// Gives each page that has no picture its card. Those no build drew yet are drawn, or left for `later`: then it says
    /// which.
    pub fn place<S: Store>(
        site: &mut Site,
        later: bool,
        outputs: &mut Outputs,
        kept: &Shelf<S>,
        known: Option<&mut Known>,
        report: &mut Report,
    ) -> Vec<Want> {
        let bare = Bare::all(site);
        let last = known.as_deref();
        let found = |card: &Card| match last.and_then(|last| last.get(card)) {
            Some(known) => Some(known.clone()),
            None => kept.find(&Sheet(card)).map(|bytes| Self::served(bytes.into())),
        };
        let mut now: BTreeMap<Card, Option<Option<Preview>>> =
            bare.par_iter().map(|page| (page.card.clone(), found(&page.card))).collect();
        let missing: Vec<_> = now.iter_mut().filter(|(_, found)| found.is_none()).collect();
        let fonts = Setter::of(&missing.iter().map(|(card, _)| card.look).collect());
        missing.into_par_iter().for_each_init(
            || fonts.easel(),
            |easel, (card, found)| {
                if !later {
                    *found = Some(Self::draw(easel, card, kept));
                } else if easel.lacks(card).is_some() {
                    Self::refuse(card, kept);
                    *found = Some(None);
                }
            },
        );
        let (mut wants, mut cards, mut taken) = (Vec::new(), BTreeMap::new(), BTreeSet::new());
        let mut undrawn = Vec::new();
        for Bare { route, source, card } in bare {
            match now.get(&card) {
                Some(Some(Some(preview))) => {
                    // Pages of one title share it.
                    let held = Holder::Ink(preview.route.clone());
                    if taken.contains(&preview.route) || outputs.take(&preview.route, Media::Png, held).is_ok() {
                        taken.insert(preview.route.clone());
                        cards.insert(route, preview.clone());
                    }
                }
                Some(Some(None)) => undrawn.push((source, card)),
                Some(None) | None => {
                    wants.push(Want {
                        file: source,
                        cost: Self::COST,
                        card: Some(card),
                        smaller: false,
                        mailed: false,
                    });
                }
            }
        }
        if let Some(known) = known {
            *known = now.into_iter().filter_map(|(card, found)| Some((card, found?))).collect();
        }
        Self::tell(&undrawn, report);
        site.cards = cards;
        wants
    }

    /// Says once which pages have no card for want of letters: the writer would else look for it where links are
    /// shown, and a site in a script ink cannot draw would be told on every page.
    fn tell(undrawn: &[(Path, Card)], report: &mut Report) {
        let mut easel = Easel::default();
        let named = undrawn.iter().any(|(_, card)| easel.lacks(card) == Some(Lack::Name));
        let problem = if named { Problem::CardName } else { Problem::CardLetters(undrawn.len()) };
        let settings = [Special::Settings.path()];
        let sources = settings.iter().filter(|_| named).chain(undrawn.iter().map(|(source, _)| source));
        let line = sources.into_iter().find_map(|source| report.line(source));
        if let Some(line) = line.filter(|_| !undrawn.is_empty()) {
            report.note(line, [problem.into()]);
        }
    }

    /// Draws these for the next build.
    pub fn make<S: Store>(cards: &[Card], kept: &Shelf<S>) {
        let fonts = Setter::of(&cards.iter().map(|card| card.look).collect());
        cards.par_iter().for_each_init(
            || fonts.easel(),
            |easel, card| {
                Self::draw(easel, card, kept);
            },
        );
    }

    /// Notes that whoever drew this one ended, so that no other build tries.
    pub fn refuse<S: Store>(card: &Card, kept: &Shelf<S>) {
        kept.keep(&Sheet(card), Drawn::NONE.to_vec());
    }

    fn draw<S: Store>(easel: &mut Easel, card: &Card, kept: &Shelf<S>) -> Option<Preview> {
        let png = easel.draw(card).unwrap_or_else(|| Drawn::NONE.to_vec());
        Self::served(kept.keep(&Sheet(card), png).into())
    }

    fn served(drawn: Drawn) -> Option<Preview> {
        let bytes: Arc<[u8]> = drawn.png()?;
        Some(Preview { route: Route::stamped("card", Hash::of(&bytes).stamp(), "png"), bytes })
    }
}
