mod alias;
mod card;
mod file;
mod found;
mod known;
mod link;
mod list;
mod order;
mod outputs;
mod picture;
mod said;
mod section;
mod series;
mod shown;
mod tag;
mod text;
mod writing;

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use model::math::Notation;
use model::{Effect, FileId, Holder, Kind, Media, Origins, Path, Problem, Report, Route, Settings, Site, Unfed, Want};
use store::{Shelf, Store};

use crate::emit::Reserved;
use crate::error::Error;
use crate::host::Host;
use crate::markdown::{Markdown, Reader, Spot};
use crate::scan::Tree;
use crate::settings::Resolved;

use alias::Aliases;
pub use card::Cards;
use found::Found;
pub use found::Key;
pub use known::Known;
use link::{Links, Names};
use list::{Lists, Maker};
use outputs::{Outputs, Refused};
use section::Sections;
use shown::{Shown, Texts};
use tag::Tags;
use writing::{Pending, Placed};

/// A site assembled from a scanned folder, with what happened to each file and where each setting came from.
#[derive(Debug)]
pub struct Assembled {
    /// The site, ready for emitters.
    pub site: Site,
    /// Every file's fate, in the order each was settled.
    pub report: Report,
    /// Where each root setting came from.
    pub origins: Origins,
    /// The server its writer sends it to, as the settings say.
    pub server: Option<model::Gate>,
    /// The account a search for its name is to find.
    pub account: Option<model::Account>,
    /// When the next post that waits is due.
    pub next: Option<Timestamp>,
    /// What is left for later, by the file it is for.
    pub wants: BTreeMap<Path, Want>,
}

/// The assembly of one build: what each file is, then addresses, then links.
pub struct Assembly<'a, S> {
    tree: &'a Tree,
    host: &'a Host,
    shelf: &'a Shelf<S>,
    known: Option<&'a mut Known>,
}

impl<'a, S: Store> Assembly<'a, S> {
    /// Starts from a scanned folder; the scan's own report entries are kept.
    #[must_use]
    pub fn new(tree: &'a Tree, host: &'a Host, shelf: &'a Shelf<S>, known: Option<&'a mut Known>) -> Self {
        Self { tree, host, shelf, known }
    }

    /// Assembles the site. Addresses are given in one order: ink's own files, sections, writings, pictures
    /// and their copies, other files, aliases, tags, then the further pages of long lists.
    ///
    /// # Errors
    /// When the root `_ink.toml` does not parse: the previous site stays.
    pub fn run(mut self) -> exn::Result<Assembled, Error> {
        let mut report = self.tree.report().clone();
        let report = &mut report;
        let limits = &self.host.limits;
        let markdown =
            Markdown { depth: limits.depth, code: limits.code, math: limits.math, notation: Notation::default() };
        let reader =
            Reader { markdown, address: &self.host.address, front: limits.front, text: limits.text, cuts: self.shelf };
        let found = Found::read(self.tree, reader, self.known.as_deref_mut(), report)?;

        let title = found.home.as_ref().and_then(|home| Some((home.path.clone(), home.title.clone()?)));
        let (root, line) = found.root.map_or((None, None), |(path, line, file)| (Some((path, file)), Some(line)));
        let resolved = Resolved::of(self.host, root.as_ref().map(|(path, file)| (path, file.clone())), title);
        let Resolved { settings, origins, notes, unlinked, newsletter, account: typed } = resolved;
        if let Some(line) = line {
            report.note(line, notes);
        }
        let (server, today) = (settings.server.clone(), settings.timezone.day(self.host.now));
        let account = Self::account(&settings, line.zip(typed), report);

        let mut outputs = Outputs::new();
        let (writings, ahead, next) = Pending::due(found.writings, today, report);
        let next = next.and_then(|day| settings.timezone.start(day));
        let (sections, writings) = Sections::collect(found.opening, writings, &mut outputs, report);
        let placed = Placed::place(writings, &sections, settings.look, &mut outputs, report);
        let sent: BTreeSet<Path> = self.tree.iter().map(|(path, _)| path.clone()).collect();
        let pages =
            placed.iter().map(|writing| &writing.text).chain(&found.home).chain(&found.footer).chain(&found.lost);
        let pages = pages.chain(sections.iter().filter_map(|s| s.readme.as_ref()));
        let secret = self.host.secret;
        let (drafts, ahead, unread, style) = (&found.drafts, &ahead, &found.unread, found.style.as_ref());
        let files: Vec<&Path> = found.pictures.iter().chain(&found.files).map(|sent| sent.path).collect();
        let texts = Texts { pages, drafts, ahead, unread, tree: self.tree, style };
        let (shown, opened) = Shown::of(texts, &files, &settings, secret, &unlinked, &sent);
        if let Some(line) = line {
            report.note(line, opened);
        }
        let pictures = shown.split(Kind::Picture, found.pictures, report);
        let files = shown.split(Kind::File, found.files, report);
        let drafts = Placed::hide(found.drafts, secret, &sections, settings.look, &mut outputs, report);
        let shrinking = picture::Shrinking { shrink: &self.host.shrink, sent: &sent };
        let known = self.known.as_deref_mut().map(|known| &mut known.pictures);
        let picture::Gallery { pictures, mut wants } =
            shrinking.place(pictures, &mut outputs, (self.shelf, known), report);
        let files = file::place(files, &mut outputs, report);
        Found::slips(self.tree, |path| shown.named(path), report);
        let front = Route::home();
        let pages = placed.iter().map(|writing| (&writing.route, &writing.text));
        let pages = pages.chain(found.home.as_ref().map(|home| (&front, home)));
        let pages = pages.chain(sections.iter().filter_map(|s| Some((&s.route, s.readme.as_ref()?))));
        let mut aliases = Aliases::take(&settings.address, pages, &mut outputs, report);
        let feeds = Aliases::feeds(&settings.address, root.as_ref().zip(line), &mut outputs, report);

        let tags = Tags::take(&placed, &mut outputs, report);
        aliases.0.extend(tags.lead_on(&mut outputs));

        let maker = Maker { writings: &placed, most: self.host.limits.list, outputs: &mut outputs };
        let lists = Lists::make(&placed, &sections, &tags, maker, report);

        let feed = settings.feed && placed.iter().any(|writing| matches!(writing.form, model::Form::Post(_)));
        // Only the whole site says whether there is a feed for whoever mails it to read.
        if let (Some(line), Some(spot), false) = (line, newsletter, feed) {
            let unfed = if settings.feed { Unfed::Early } else { Unfed::Off };
            report.note(line, [spot.note(Problem::NewsletterUnfed(unfed))]);
        }
        let search = settings.search && self.host.search && Self::searched(&mut outputs, report);
        let names = Names::new(&settings, &placed, &sections, found.home.as_ref());
        let links = Links::new(&placed, &sections, &pictures, found.home.as_ref(), &aliases, names, report)
            .hiding(&drafts, [&settings.address, &settings.given])
            .carrying(&files)
            .and(tags.index.iter().chain(lists.routes()).chain(feeds.iter().filter(|_| feed)).cloned())
            .and(Reserved::linkable(feed).chain(search.then(Route::search)))
            .guessing(self.host.limits.notes);
        let (home, footer, lost, style) = (found.home, found.footer, found.lost, found.style.map(|(_, css)| css));
        let parts = order::Parts {
            settings,
            feed,
            search,
            placed,
            drafts,
            sections,
            home,
            footer,
            lost,
            style,
            pictures,
            narrowest: self.host.shrink.widths.iter().min().copied(),
            files,
            aliases,
            tags,
            lists,
        };
        let mut site = parts.order(&links, report);
        file::stray(report);
        site.feeds = feeds;
        let mail = picture::Mail { shrinking: &shrinking, tree: self.tree };
        for (file, cost) in mail.place(&mut site, &mut outputs, self.shelf, report) {
            picture::Mail::wait(&mut wants, file, cost);
        }
        if self.host.cards {
            let known = self.known.map(|known| &mut known.cards);
            let cards = Cards::place(&mut site, self.host.shrink.later, &mut outputs, self.shelf, known, report);
            wants.extend(cards.into_iter().map(|want| (want.file.clone(), want)));
        }
        Ok(Assembled { site, report: std::mem::take(report), origins, server, account, next, wants })
    }

    /// The account a search for the site finds, which is noted where it was typed.
    fn account(settings: &Settings, typed: Option<(FileId, Spot)>, report: &mut Report) -> Option<model::Account> {
        // The site itself has no accounts: a search that came back to it would go round.
        let account = settings.account().filter(|account| account.host() != settings.address.name())?;
        if let Some((line, spot)) = typed {
            let asked = format!("@{}@{}", account.name(), settings.address.name());
            report.note(line, [spot.note(Problem::MeEffect(Effect::Find(asked, account.clone())))]);
        }
        Some(account.clone())
    }

    /// Takes the address the site is searched at, unless a file has it, which is noted there: it goes before ink's page.
    fn searched(outputs: &mut Outputs, report: &mut Report) -> bool {
        let route = Route::search();
        let taken = outputs.take(&route, Media::Html, Holder::Ink(route.clone()));
        if let Err(Refused::Taken(Holder::File(path))) = &taken
            && let Some(line) = report.line(path)
        {
            report.note(line, [Problem::SearchTaken(route).into()]);
        }
        taken.is_ok()
    }
}
