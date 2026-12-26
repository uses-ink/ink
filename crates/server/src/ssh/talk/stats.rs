mod one;
mod part;
mod rows;
mod sheet;

use std::sync::Arc;

use jiff::civil::DateTime;
use model::{Fate, Place, Route, Visible, Why};
use russh::Error;
use show::{Bars, Join, Line, Page, Tone};
use strum::VariantArray as _;
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::press::Desk;
use crate::reads::{Count, Day, Often, Over, Page as At, Series, Span};
use crate::ssh::ask::{Form, Numbers, Of, Part, Verb};
use sheet::Sheet;

/// What a page of numbers is about, once it is known to be there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum About {
    Part(Part),
    Page(At),
}

impl Talk {
    /// The most pages, or hosts, that are named among other things. What there is of them is a word away.
    const MOST: usize = 5;

    /// Says how often a writer's pages are read, which most, and where their readers come from; or all there is of one of
    /// these.
    pub(super) async fn stats(&self, desk: &Arc<Desk>, asked: &Numbers) -> Result<End, Error> {
        let Some((count, now)) = self.count(desk) else { return self.say.sorry().await };
        let about = match &asked.of {
            Of::Site => None,
            Of::One(part) => Some(About::Part(*part)),
            Of::Page(place) => {
                let page = match self.found(desk, &count, place).await {
                    Ok(page) => page,
                    Err(why) => {
                        self.say.no(why).await?;
                        let pages = self.say.typed(Verb::Stats, &[Part::Pages.into()]);
                        self.say.note(pages.and(Tone::Quiet.say("  every page that was read"))).await?;
                        return Ok(End::Failed);
                    }
                };
                Some(About::Page(page))
            }
        };
        // One page is seen over its life, and all else as it is now.
        let whole = if matches!(about, Some(About::Page(_))) { Span::All } else { Span::default() };
        let over = Over { count: &count, span: asked.span.unwrap_or(whole), now };
        match (asked.form, &about) {
            (Form::Csv, _) => {
                let sheet = Sheet::of(&over, about.as_ref(), self.press.address(&desk.handle));
                self.written(desk, sheet.csv()).await
            }
            (Form::Page, None) => self.say.page(&self.readers(desk, &over)).await,
            (Form::Page, Some(about)) => self.say.page(&self.about(desk, &over, about)).await,
        }
    }

    async fn written(&self, desk: &Desk, text: exn::Result<String, sheet::Unwritten>) -> Result<End, Error> {
        match text {
            Ok(text) => self.say.reply(&text).await.map(|()| End::Done),
            Err(error) => {
                tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a writer got no numbers");
                self.say.sorry().await
            }
        }
    }

    /// All that is counted of a writer's site; none when it is not known, and the host is told why.
    pub(super) fn count(&self, desk: &Desk) -> Option<(Count, DateTime)> {
        let found = block_in_place(|| self.press.reads(&desk.handle));
        found
            .map_err(|error| {
                tracing::error!(handle = %desk.handle, error = %Why::of(&error), "how often a site is read is not known");
            })
            .ok()
    }

    /// The page at an address, or the one a file of theirs is; or else why there is none.
    async fn found(&self, desk: &Arc<Desk>, count: &Count, place: &Place) -> Result<At, String> {
        let Place::At(path) = place else { return Ok(At(Route::home())) };
        let there = |page: &At| count.pages.get(page).is_some() || self.press.has(&desk.handle, &page.0);
        let mut routes = [Route::under(path), Route::kept(path)].map(At).into_iter();
        if let Some(page) = routes.find(there) {
            return Ok(page);
        }
        let filing = self.built(desk).await.map(|told| told.files).unwrap_or_default();
        let file = filing.files.iter().find(|file| file.name == path.as_str());
        if let Some(Fate::Published(_, route)) = file.map(|file| &file.fate) {
            return Ok(At(route.clone()));
        }
        // Where the list has no room for all of them, that a file is not on it says nothing.
        Err(if file.is_none() && filing.left > 0 {
            let name = Visible::line(path.as_str());
            format!("there are too many files to look {name} up: say the address of its page")
        } else {
            let name = if path.extension().is_none() { Route::under(path).to_string() } else { path.to_string() };
            format!("nothing of yours is at {}, and nobody read it", Visible::line(&name))
        })
    }

    /// The first screen: the numbers, the first of each part, and what more there is.
    fn readers(&self, desk: &Desk, over: &Over<'_>) -> Page {
        let page = self.headline(desk, over);
        if over.count.site.all == 0 {
            return page;
        }
        let pages = over.pages();
        let read =
            Self::table(pages.iter().take(Self::MOST).map(|(page, often)| (self.name(desk, page), *often)), false);
        let read = if read.0.is_empty() {
            Page::default()
        } else {
            Page::default().line(Tone::Ink.say("read most")).under(read)
        };
        let from = Self::origins(over);
        let mut asks: Vec<[Line; 2]> = Part::VARIANTS
            .iter()
            .filter_map(|part| Some(Say::ask(Verb::Stats, &[part.into()], Tone::Quiet.say(Self::more(over, *part)?))))
            .collect();
        if let Some((page, _)) = pages.first() {
            asks.push(Say::ask(Verb::Stats, &[page.0.as_str()], Tone::Quiet.say("one page, over its life")));
        }
        let (_, next) = over.span.next();
        let others = Span::round().into_iter().filter(|(span, _, typed)| *span != over.span && *typed != next);
        let others: Vec<_> = others.map(|(.., typed)| typed).collect();
        asks.push(Say::ask(Verb::Stats, &[next], Tone::Quiet.say(format!("or {}", others.join(", ")))));
        self.say.asks(page.beside(read, from), asks)
    }

    /// How often it was read and before that, and the chart.
    pub(super) fn headline(&self, desk: &Desk, over: &Over<'_>) -> Page {
        let head = |line: Line| Line::from(Tone::Ink.say("stats")).and("  ").then(line);
        let site = &over.count.site;
        if site.all == 0 {
            let send = Line::from(Tone::Quiet.say("send someone your address: ")).then(self.site(&desk.handle).into());
            let page = Page::default().line(Say::head("stats", "nobody has opened a page of yours yet"));
            return Self::anew(over).into_iter().chain([send]).fold(page, Page::line);
        }
        let page = Page::default().line(head(Self::says(over.all(), over.span, site)));
        Self::anew(over).into_iter().fold(page, Page::line).gap().chart(Self::chart(&over.bars(), Join::Sum))
    }

    /// That the numbers of before are lost, if they are.
    fn anew(over: &Over<'_>) -> Option<Line> {
        let since = Self::date(over.count.anew?);
        Some(Tone::Quiet.say(format!("counted anew since {since}: what was there before can't be read")).into())
    }

    /// Those numbers in a line: how often, and how often before; or since when, while there is no before.
    fn says(often: Often, span: Span, of: &Series) -> Line {
        let since = of.since.map(|day| format!(" since {}", Self::date(day))).unwrap_or_default();
        if span == Span::All {
            return Line::from(Self::reads(often.now)).and(Tone::Quiet.say(since));
        }
        let more = match often.before {
            // Two times of nothing say less than that there was something once.
            Some(before) if often.now + before > 0 => format!(", {before} {}", span.earlier()),
            _ if often.now == of.all => format!(", all{since}"),
            _ => format!(", {} in all{since}", of.all),
        };
        Line::from(format!("{} {}", Self::reads(often.now), span.says())).and(Tone::Quiet.say(more))
    }

    fn date(day: Day) -> String {
        day.0.strftime("%B %-d, %Y").to_string()
    }

    /// How often pages were read over that time, in the words every screen has for it: `48 reads in 30 days`.
    pub(super) fn total(over: &Over<'_>) -> String {
        format!("{} {}", Self::reads(over.all().now), over.span.says())
    }

    fn reads(count: u64) -> String {
        format!("{count} {}", if count == 1 { "read" } else { "reads" })
    }

    /// The bars of the days that are told apart and how many reads they are, in one row.
    pub(super) fn row(over: &Over<'_>) -> Line {
        let bars = Tone::Note.say(Bars(&over.bars().counts()).to_string());
        Line::from(bars).and("  ").and(Self::total(over))
    }

    /// That row for one who looks at all there is; none when nobody came yet.
    pub(super) fn lately(&self, desk: &Desk) -> Option<Line> {
        let (count, now) = self.count(desk)?;
        let over = Over { count: &count, span: Span::default(), now };
        (count.site.all > 0).then(|| Line::from(Tone::Ink.say("readers")).and("  ").then(Self::row(&over)))
    }
}
