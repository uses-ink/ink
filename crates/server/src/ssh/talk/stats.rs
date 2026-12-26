use model::Why;
use russh::Error;
use show::{Chart, Columns, Line, Page, Tone, Words};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::press::Desk;
use crate::reads::Count;

impl Talk {
    /// The most pages, or hosts, that are named.
    const MOST: usize = 10;

    /// Says how often a writer's pages are read, which most, and where their readers come from.
    pub(super) async fn stats(&self, desk: &Desk) -> Result<End, Error> {
        self.show(self.readers(desk)).await
    }

    /// The same as a page; none when it is not known.
    pub(super) fn readers(&self, desk: &Desk) -> Option<Page> {
        let (count, today) = match block_in_place(|| self.press.reads(&desk.handle)) {
            Ok(found) => found,
            Err(error) => {
                tracing::error!(handle = %desk.handle, error = %Why::of(&error), "how often a site is read is not known");
                return None;
            }
        };
        let Some(since) = count.since else {
            let page = Page::default().line(Say::head("stats", "nobody has opened a page of yours yet"));
            let send = Line::from(Tone::Quiet.say("send someone your address: ")).then(self.site(&desk.handle).into());
            return Some(page.line(send));
        };
        let days = count.days(today);
        let lately = Self::reads(days.iter().sum());
        let all = format!("{} since {}", count.all(), since.strftime("%B %-d, %Y"));
        let site = block_in_place(|| self.press.shown(&desk.handle));
        let pages = Self::table(&Count::top(&count.pages, today), |page| {
            let name = Words::from(page.to_string());
            site.as_ref().map_or(name.clone(), |site| name.to(site.at(page)))
        });
        // No links there: anyone can say they came from anywhere.
        let from = Self::table(&Count::top(&count.from, today), |host| host.clone().into());
        let head = Line::from(Tone::Ink.say("stats")).and("  ").and(lately).and(Tone::Quiet.say(format!(", {all}")));
        let page = Page::default().line(head).gap().chart(Self::chart(days));
        let [pages, from] = [("read most", pages), ("came from", from)].map(|(about, rows)| {
            if rows.0.is_empty() { Page::default() } else { Page::default().line(Tone::Ink.say(about)).under(rows) }
        });
        Some(page.beside(pages, from))
    }

    /// The last days, one bar for each.
    fn chart(days: Vec<u64>) -> Chart {
        let first = Tone::Quiet.say(format!("{} days ago", Count::DAYS - 1));
        Chart { values: days, first, last: Tone::Quiet.say("today") }
    }

    /// The same without the tables, for one who looks at all there is; none when nobody came yet.
    pub(super) fn lately(&self, desk: &Desk) -> Option<Page> {
        // `readers` says what is wrong.
        let (count, today) = block_in_place(|| self.press.reads(&desk.handle)).ok()?;
        count.since?;
        let days = count.days(today);
        let head = Say::head("readers", Self::reads(days.iter().sum()));
        Some(Page::default().line(head).gap().chart(Self::chart(days)))
    }

    /// How many pages were read in the days that are told apart.
    pub(super) fn reads(count: u64) -> String {
        format!("{count} {} in {} days", if count == 1 { "read" } else { "reads" }, Count::DAYS)
    }

    /// The first of them, each after its number, all numbers ending in one column.
    fn table<T>(top: &[(&T, u64)], name: impl Fn(&T) -> Words) -> Columns<2> {
        let wide = top.first().map_or(0, |(_, count)| count.to_string().len());
        let row = |(what, count): &(&T, u64)| [format!("{count:>wide$}").into(), name(what).into()];
        let mut rows: Vec<[Line; 2]> = top.iter().take(Self::MOST).map(row).collect();
        if let Some(more) = top.len().checked_sub(Self::MOST).filter(|more| *more > 0) {
            rows.push([Line::default(), Tone::Quiet.say(format!("and {more} more")).into()]);
        }
        Columns(rows)
    }
}
