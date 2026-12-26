use jiff::civil::DateTime;
use show::{Columns, Line, Page, Tone};
use strum::VariantArray as _;
use tui::{Hint, Key};

use super::super::Talk;
use super::super::stats::About;
use super::Visit;
use super::view::{Items, hint};
use crate::reads::{Count, Over};
use crate::ssh::ask::Part;

/// What was counted when the tab was opened, and what its rows are about.
#[derive(Debug)]
pub struct Counted {
    count: Count,
    now: DateTime,
    pub rows: Vec<About>,
}

/// The stats tab: the first screen of the numbers, each page and part of which can be opened.
impl Visit<'_> {
    /// How many pages are among the rows; the others are under a row of their own.
    const PAGES: usize = 10;

    pub(super) fn numbers(&mut self) -> (Page, Vec<Hint>) {
        let Some((count, now)) = self.talk.count(self.desk) else { return (Self::broken(), Vec::new()) };
        let over = Over { count: &count, span: self.span, now };
        let page = self.talk.headline(self.desk, &over);
        if count.site.all == 0 {
            return (page, Vec::new());
        }
        let read = over.pages();
        let read = || read.iter().take(Self::PAGES);
        let parts: Vec<_> = Part::VARIANTS.iter().filter_map(|part| Some((*part, Talk::more(&over, *part)?))).collect();
        let more = parts.iter().map(|(part, says)| {
            let name: &'static str = part.into();
            [Line::from(name), Tone::Quiet.say(says.clone()).into()]
        });
        let most = Page::default().line(Tone::Ink.say("read most"));
        let most = most.picks(Talk::table(read().map(|(page, often)| (page.0.to_string().into(), *often)), false));
        let page = page.beside(most, Talk::origins(&over));
        let page = page.line(Tone::Ink.say("more")).picks(Columns(more.collect()));
        let pages = read().map(|(page, _)| About::Page((*page).clone()));
        let rows = pages.chain(parts.iter().map(|(part, _)| About::Part(*part))).collect();
        let (_, next) = self.span.next();
        self.items = Items::Numbers(Box::new(Counted { count, now, rows }));
        (page, vec![hint(Key::Enter, "enter", "open"), hint(Key::Char('t'), "t", next)])
    }

    /// All there is of one row, over the same time.
    pub(super) fn figures(&self, counted: &Counted, about: &About) -> Page {
        let over = Over { count: &counted.count, span: self.span, now: counted.now };
        self.talk.about(self.desk, &over, about)
    }
}
