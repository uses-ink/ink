use show::{Join, Line, Page, Tone};

use super::{About, Talk};
use crate::press::Desk;
use crate::reads::{Over, Page as At, Series, Span};

impl Talk {
    /// All there is of one page, or of one part.
    pub(in crate::ssh::talk) fn about(&self, desk: &Desk, over: &Over<'_>, about: &About) -> Page {
        match about {
            About::Part(part) => self.part(desk, over, *part),
            About::Page(page) => self.one(desk, over, page),
        }
    }

    /// One page: how often it was read over that time, its best day, and who led there.
    fn one(&self, desk: &Desk, over: &Over<'_>, page: &At) -> Page {
        let name = Line::from(Tone::Ink.say("stats")).and("  ").then(self.name(desk, page));
        let Some(series) = over.count.pages.get(page) else {
            return Page::default().line(name).line(Tone::Quiet.say("nobody has opened it yet"));
        };
        let links = over.links(page);
        let head = Page::default().line(name).line(Self::life(over, series));
        let chart = Self::chart(&over.by(series), Join::Sum);
        let best = series.best.map(|(day, most)| format!("  {}, {}", Self::reads(most), Self::date(day)));
        let best = best.map(|best| Line::from(Tone::Ink.say("best day")).and(best));
        let page = head.gap().chart(chart);
        best.map_or(page.clone(), |best| page.line(best).gap()).then(Self::origin(links, over.of(series).now))
    }

    /// How often it was read over that time and in all, or lately beside a whole life that is longer.
    fn life(over: &Over<'_>, series: &Series) -> Line {
        let says = Self::says(over.of(series), over.span, series);
        let lately = Over { span: Span::default(), ..*over }.of(series).now;
        match over.span {
            Span::All if lately < series.all => {
                says.and(Tone::Quiet.say(format!(", {lately} in the last {} days", Span::default().count())))
            }
            Span::All => says,
            _ if over.of(series).before.is_some_and(|before| before > 0) => {
                says.and(Tone::Quiet.say(format!(", {} in all", series.all)))
            }
            _ => says,
        }
    }
}
