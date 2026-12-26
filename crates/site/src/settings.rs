#[cfg(test)]
mod tests;

use crate::host::Host;
use crate::markdown::Spot;
use crate::table::{Fault, Table, Toml, Typed, Words};
use model::math::Notation;
use model::{
    Account, Diagnostic, Effect, Elsewhere, Gate, Key, Lang, Look, Mail, Me, Origin, Origins, Path, Problem, Settings,
    Signup, Zone,
};

const WORDS: Words = Words {
    misfit: Problem::SettingsValue,
    unknown: Problem::SettingsUnknown,
    idle: |key| Problem::SettingsIdle { key },
};

/// What `_ink.toml` at the root says, and what was wrong with the rest.
#[derive(Debug, Default, Clone)]
pub struct File {
    title: Option<String>,
    description: Option<String>,
    look: Option<Look>,
    math: Option<Notation>,
    lang: Option<Lang>,
    author: Option<String>,
    credit: Option<bool>,
    feed: Option<bool>,
    aliases: Vec<Typed<String>>,
    search: Option<bool>,
    timezone: Option<Zone>,
    me: Vec<Me>,
    mentions: Option<Elsewhere>,
    newsletter: Option<Typed<Signup>>,
    server: Option<Gate>,
    /// Where the account in `me` is typed.
    account: Option<Spot>,
    unlinked: Vec<Typed<String>>,
    notes: Vec<Diagnostic>,
}

/// The settings of one section, every value checked.
#[derive(Debug, Default)]
pub struct Section {
    /// The section's title in lists and its header.
    pub title: Option<String>,
    /// The look of the section and what is in it.
    pub look: Option<Look>,
    /// The language of the formulas in it.
    pub math: Option<Notation>,
    /// The language what is in it is written in.
    pub lang: Option<Lang>,
}

/// Settings once every layer is applied, where each value came from, and what was wrong.
#[derive(Debug)]
pub struct Resolved {
    /// The settings.
    pub settings: Settings,
    /// Where each came from.
    pub origins: Origins,
    /// Where `newsletter` is typed, for what only the whole site can say of it.
    pub newsletter: Option<Spot>,
    /// Where the account in `me` is typed.
    pub account: Option<Spot>,
    /// Unknown keys and values of the wrong kind.
    pub notes: Vec<Diagnostic>,
    /// What goes up though no page links to it, as written.
    pub unlinked: Vec<Typed<String>>,
}

impl File {
    /// The language of the formulas of the site, if it says one.
    #[must_use]
    pub fn math(&self) -> Option<Notation> {
        self.math
    }

    /// The addresses the feed had before, as written.
    pub(crate) fn aliases(&self) -> &[Typed<String>] {
        &self.aliases
    }

    /// Reads `_ink.toml`.
    ///
    /// # Errors
    /// Where and why it does not parse: the caller stops the build.
    pub fn parse(text: &str) -> Result<Self, Fault> {
        let mut table = Table::<Toml>::read(text, 1, Key::SITE, &WORDS)?;
        let (feed, search, credit) = (table.flag(Key::Feed), table.flag(Key::Search), table.flag(Key::Credit));
        let me = table.list(Key::Me);
        let told = Self::told(&me);
        let account = me.iter().find(|entry| matches!(entry.value, Me::Account(_))).map(|entry| entry.spot);
        let mut file = Self {
            title: table.value(Key::Title).map(|title| title.value),
            description: table.value(Key::Description).map(|description| description.value),
            look: table.value(Key::Look).map(|look| look.value),
            math: table.value(Key::Math).map(|math| math.value),
            lang: table.value(Key::Lang).map(|lang| lang.value),
            author: table.value(Key::Author).map(|author| author.value),
            feed: table.noted(feed).map(|feed| feed.value),
            search: table.noted(search).map(|search| search.value),
            credit: table.noted(credit).map(|credit| credit.value),
            aliases: table.list(Key::Aliases),
            timezone: table.value(Key::Timezone).map(|zone| zone.value),
            me: me.into_iter().map(|entry| entry.value).collect(),
            account,
            mentions: table.value(Key::Mentions).map(|taker| taker.value),
            newsletter: table.value(Key::Newsletter),
            server: table.value(Key::Server).map(|server| server.value),
            unlinked: table.list(Key::Unlinked),
            notes: table.finish(),
        };
        file.notes.extend(told);
        Ok(file)
    }

    /// What the entries of `me` that are no pages do, told where each is typed. What a search for an account finds is
    /// told once the site is known.
    fn told(me: &[Typed<Me>]) -> Vec<Diagnostic> {
        let (mut replies, mut found) = (None, None::<&Account>);
        let mut told = Vec::new();
        for Typed { value, spot } in me {
            match value {
                Me::Mail(mail) => {
                    told.push(spot.note(match replies {
                        None => Problem::MeEffect(Effect::Reply(mail.clone())),
                        Some(first) => Problem::MeEffect(Effect::Nothing(Me::Mail(Mail::clone(first)))),
                    }));
                    replies = replies.or(Some(mail));
                }
                Me::Account(account) => {
                    told.extend(
                        found.map(|first| spot.note(Problem::MeEffect(Effect::Nothing(Me::Account(first.clone()))))),
                    );
                    found = found.or(Some(account));
                }
                Me::Page(_) => {}
            }
        }
        told
    }
}

impl Section {
    /// Reads a section's `_ink.toml`; a broken one is a note and counts as empty.
    #[must_use]
    pub fn parse(text: &str) -> (Self, Vec<Diagnostic>) {
        match Table::<Toml>::read(text, 1, Key::SECTION, &WORDS) {
            Ok(mut table) => {
                let title = table.value(Key::Title).map(|title| title.value);
                let look = table.value(Key::Look).map(|look| look.value);
                let math = table.value(Key::Math).map(|math| math.value);
                let lang = table.value(Key::Lang).map(|lang| lang.value);
                (Self { title, look, math, lang }, table.finish())
            }
            Err(fault) => (Self::default(), vec![fault.note(text, 1, Problem::SettingsSyntax)]),
        }
    }
}

impl Resolved {
    /// Applies the layers: ink's defaults, then the host, then the title of the root readme, then the root
    /// `_ink.toml`.
    #[must_use]
    pub fn of(host: &Host, file: Option<(&Path, File)>, home: Option<(Path, String)>) -> Self {
        let mut origins = Origins::default();
        let (path, file) = file.map_or((None, File::default()), |(path, file)| (Some(path.clone()), file));
        let from = || path.clone().map_or(Origin::Default, Origin::File);
        let (readme, heading) = home.map_or((Origin::Host, None), |(path, title)| (Origin::Front(path), Some(title)));
        let titles = [(heading, readme), (file.title, from())];
        let typed = file.newsletter.as_ref().map(|typed| typed.spot);
        let account = file.account;
        let settings = Settings {
            address: origins.pick(Key::Address, (host.address.clone(), Origin::Host), []),
            given: host.given.clone().unwrap_or_else(|| host.address.clone()),
            title: origins.pick(Key::Title, (host.name.clone(), Origin::Host), titles),
            description: origins.pick(
                Key::Description,
                (None, Origin::Default),
                [(file.description.map(Some), from())],
            ),
            look: origins.pick(Key::Look, (Look::Quiet, Origin::Default), [(file.look, from())]),
            math: origins.pick(Key::Math, (Notation::default(), Origin::Default), [(file.math, from())]),
            lang: origins.pick(Key::Lang, (None, Origin::Default), [(file.lang.map(Some), from())]),
            feed: origins.pick(Key::Feed, (true, Origin::Default), [(file.feed, from())]),
            search: origins.pick(Key::Search, (true, Origin::Default), [(file.search, from())]),
            credit: origins
                .pick(Key::Credit, (true, Origin::Default), [(file.credit, from())])
                .then(|| host.ink.clone())
                .flatten(),
            author: origins.pick(Key::Author, (None, Origin::Default), [(file.author.map(Some), from())]),
            timezone: origins.pick(Key::Timezone, (Zone::UTC, Origin::Default), [(file.timezone, from())]),
            me: origins.pick(
                Key::Me,
                (Vec::new(), Origin::Default),
                [((!file.me.is_empty()).then_some(file.me), from())],
            ),
            mentions: origins.pick(Key::Mentions, (None, Origin::Default), [(file.mentions.map(Some), from())]),
            newsletter: origins.pick(
                Key::Newsletter,
                (None, Origin::Default),
                [(file.newsletter.map(|page| Some(page.value)), from())],
            ),
            server: origins.pick(Key::Server, (None, Origin::Default), [(file.server.map(Some), from())]),
        };
        Self { settings, origins, newsletter: typed, account, notes: file.notes, unlinked: file.unlinked }
    }
}
