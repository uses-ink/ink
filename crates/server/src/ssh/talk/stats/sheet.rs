use exn::ResultExt as _;
use model::Address;
use serde::Serialize;

use super::About;
use crate::reads::{Astray, Bars, Host, Often, Over, Pace, Page, Source};
use crate::ssh::ask::Part;

/// Numbers for a program. Those of all kinds are in one column.
pub(super) struct Sheet(Vec<Row>);

/// One of them. Programs go by the names of its fields.
#[derive(Serialize)]
struct Row {
    #[serde(rename = "type")]
    what: &'static str,
    name: String,
    /// Where someone was who went to an address that leads nowhere; empty on all other rows.
    from: String,
    count: u64,
    /// The same in as much time before, where that was counted.
    before: Option<u64>,
}

impl Sheet {
    /// All of a site, or what there is of one page or part.
    pub fn of(over: &Over<'_>, about: Option<&About>, site: Option<Address>) -> Self {
        let site = || Self::row("total", site.map(|site| site.to_string()).unwrap_or_default(), over.all());
        Self(match about {
            None => {
                let parts = [Part::Pages, Part::From, Part::Feed, Part::Lost];
                let parts = parts.into_iter().flat_map(|part| Self::part(over, part));
                std::iter::once(site()).chain(Self::times(over.bars())).chain(parts).collect()
            }
            Some(About::Part(part)) => std::iter::once(site()).chain(Self::part(over, *part)).collect(),
            Some(About::Page(page)) => {
                let series = over.count.pages.get(page);
                let often = series.map_or(Self::often(0), |series| over.of(series));
                let times = series.into_iter().flat_map(|series| Self::times(over.by(series)));
                let links = over.links(page).into_iter();
                let links = links.map(|(host, reads)| Self::host(host, Self::often(reads)));
                std::iter::once(Self::row("total", Self::name(page), often)).chain(times).chain(links).collect()
            }
        })
    }

    fn row(what: &'static str, name: String, Often { now: count, before }: Often) -> Row {
        Row { what, name, from: String::new(), count, before }
    }

    fn host(host: &Host, often: Often) -> Row {
        Self::row("from", host.to_string(), often)
    }

    /// Where someone was, when that has no name.
    fn nameless<H>(source: &Source<H>) -> &'static str {
        match source {
            Source::Own => "own",
            Source::Unsaid => "unsaid",
            Source::Host(_) => "other",
        }
    }

    fn name(page: &Page) -> String {
        page.0.href().to_owned()
    }

    /// Something that is not set beside the time before.
    fn often(now: u64) -> Often {
        Often { now, before: None }
    }

    fn times(bars: Bars) -> impl Iterator<Item = Row> {
        let form = match bars.pace {
            Pace::Hour => "%Y-%m-%dT%H:00Z",
            Pace::Day => "%Y-%m-%d",
            Pace::Month => "%Y-%m",
        };
        let pace: &'static str = bars.pace.into();
        let each = bars.each.into_iter();
        each.map(move |(at, reads)| Self::row(pace, at.strftime(form).to_string(), Self::often(reads)))
    }

    fn part(over: &Over<'_>, part: Part) -> Vec<Row> {
        match part {
            Part::Pages => {
                over.pages().into_iter().map(|(page, often)| Self::row("page", Self::name(page), often)).collect()
            }
            Part::From => {
                let hosts = over.hosts().into_iter().map(|(host, often)| Self::host(host, often));
                let rest =
                    over.rest().map(|(source, often)| Self::row("from", Self::nameless(&source).to_owned(), often));
                hosts.chain(rest).collect()
            }
            Part::Feed => {
                let feeds = over.feeds().into_iter();
                feeds.map(|(name, many)| Self::row("feed", name.to_string(), Self::often(many))).collect()
            }
            Part::Lost => {
                let lost = over.lost().into_iter().flat_map(|Astray { page, from }| {
                    let name = page.map(Self::name).unwrap_or_default();
                    from.into_iter().map(move |(source, count)| {
                        let from = match source {
                            Source::Host(Some(host)) => host.to_string(),
                            other => Self::nameless(&other).to_owned(),
                        };
                        Row { from, ..Self::row("lost", name.clone(), Self::often(count)) }
                    })
                });
                lost.collect()
            }
        }
    }

    /// As a table whose first row says what the others are of.
    pub fn csv(&self) -> exn::Result<String, Unwritten> {
        let mut out = csv::Writer::from_writer(Vec::new());
        for row in &self.0 {
            out.serialize(row).or_raise(|| Unwritten)?;
        }
        String::from_utf8(out.into_inner().or_raise(|| Unwritten)?).or_raise(|| Unwritten)
    }
}

/// Numbers could not be written down.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("numbers could not be written for a program")]
pub(super) struct Unwritten;
