use show::{Chart, Columns, Join, Line, Page, Tone, grid};

use super::Talk;
use crate::press::Desk;
use crate::reads::{Bars, Host, Often, Over, Pace, Page as At};

impl Talk {
    /// The hosts that led here most, and all the rest in one row, so that they add up.
    pub(in crate::ssh::talk) fn origins(over: &Over<'_>) -> Page {
        let hosts = over.hosts();
        let hosts: Vec<_> = hosts.iter().take(Self::MOST).map(|(host, often)| (*host, often.now)).collect();
        Self::origin(hosts, over.all().now)
    }

    /// The same of any hosts, beside how often there was something in all.
    pub(super) fn origin(hosts: Vec<(&Host, u64)>, all: u64) -> Page {
        let rest = all.saturating_sub(Over::sum(&hosts));
        // No links there: anyone can say they came from anywhere.
        let hosts = hosts.into_iter().map(|(host, now)| (Line::from(host.to_string()), Often { now, before: None }));
        let rest = Some((Tone::Quiet.say("others, own pages, not said").into(), Often { now: rest, before: None }));
        let rows = Self::table(hosts.chain(rest.filter(|(_, rest)| rest.now > 0)), false);
        if rows.0.is_empty() { Page::default() } else { Page::default().line(Tone::Ink.say("came from")).under(rows) }
    }

    /// Each after its number, with `both` after the number before too; all numbers end in one column.
    pub(in crate::ssh::talk) fn table(rows: impl Iterator<Item = (Line, Often)>, both: bool) -> Columns<2> {
        let rows: Vec<_> = rows.collect();
        let wide = |of: fn(&Often) -> Option<u64>| {
            rows.iter().filter_map(|(_, often)| of(often)).max().map_or(0, |most| most.to_string().len())
        };
        let gap = grid::EDGE.into();
        let (now, before) = (wide(|often| Some(often.now)), wide(|often| often.before));
        let row = |(name, often): &(Line, Often)| {
            let count = Line::from(format!("{:>now$}", often.now));
            let past = often.before.filter(|_| both).map(|past| Tone::Quiet.say(format!("{:gap$}{past:>before$}", "")));
            [past.map_or(count.clone(), |past| count.and(past)), name.clone()]
        };
        Columns(rows.iter().map(row).collect())
    }

    pub(super) fn chart(bars: &Bars, join: Join) -> Chart {
        let (pace, form, last) = match bars.pace {
            Pace::Hour => ("hours", "%b %-d, %H:00 UTC", "now"),
            Pace::Day => ("days", "%b %-d", "today"),
            Pace::Month => ("months", "%b %Y", "now"),
        };
        let first = bars.each.first().map(|(at, _)| at.strftime(form).to_string()).unwrap_or_default();
        // How many follow goes up and down by a few: none of that stands out.
        let most = bars.most().filter(|_| join == Join::Sum).map(|(at, _)| at.strftime(form).to_string());
        Chart { values: bars.counts(), pace, join, first: Tone::Quiet.say(first), last: Tone::Quiet.say(last), most }
    }

    /// The address of a page, which leads there.
    pub(super) fn name(&self, desk: &Desk, page: &At) -> Line {
        let name = show::Words::from(page.0.to_string());
        let site = self.press.address(&desk.handle).filter(|_| self.press.has(&desk.handle, &page.0));
        site.map_or(name.clone(), |site| name.to(site.at(&page.0))).into()
    }
}
