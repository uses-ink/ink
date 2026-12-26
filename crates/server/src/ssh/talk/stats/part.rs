use model::Key;
use show::{Columns, Join, Line, Page, Tone};

use super::{Say, Talk};
use crate::press::Desk;
use crate::reads::{Astray, Day, Host, Often, Over, Source, Span, Step as _};
use crate::ssh::ask::Part;

impl Part {
    fn name(self) -> &'static str {
        self.into()
    }
}

impl Talk {
    /// What there is to see of a part, in a few words; none when there is nothing.
    pub(in crate::ssh::talk) fn more(over: &Over<'_>, part: Part) -> Option<String> {
        Some(match part {
            Part::Pages => match over.pages().len() {
                0 => return None,
                1 => "the one that was read".to_owned(),
                many => format!("all {many} that were read"),
            },
            Part::From => match over.hosts().len() {
                0 => return None,
                1 => "the one site that led here".to_owned(),
                many => format!("all {many} sites that led here"),
            },
            Part::Feed => match over.follow(Day::of(over.now)) {
                0 => return None,
                many => Self::follow(many),
            },
            Part::Lost => match over.lost().iter().map(|astray| usize::from(astray.page.is_some())).sum() {
                0 if over.lost().is_empty() => return None,
                0 => "links to addresses you never had".to_owned(),
                1 => "1 address leads nowhere".to_owned(),
                many => format!("{many} addresses lead nowhere"),
            },
        })
    }

    pub(super) fn part(&self, desk: &Desk, over: &Over<'_>, part: Part) -> Page {
        match part {
            Part::Pages => self.pages(desk, over),
            Part::From => Self::from(over),
            Part::Feed => Self::feed(over),
            Part::Lost => Self::lost(over),
        }
    }

    /// Every page that was read, each beside how often it was before.
    fn pages(&self, desk: &Desk, over: &Over<'_>) -> Page {
        let pages = over.pages();
        let what = Self::beside("reads", over, pages.iter().any(|(_, often)| often.before.is_some()));
        let rows = Self::table(pages.iter().map(|(page, often)| (self.name(desk, page), *often)), true);
        Self::or(
            Page::default().line(Say::head(Part::Pages.name(), what)).under(rows),
            pages.is_empty(),
            "none was read",
        )
    }

    /// Where readers came from: each site, and what is none with a name.
    fn from(over: &Over<'_>) -> Page {
        let rest = over.rest().map(|(source, often)| (Tone::Quiet.say(Self::nameless(&source)).into(), often));
        let hosts = over.hosts().into_iter().map(|(host, often)| (Line::from(host.to_string()), often));
        let all: Vec<_> = hosts.chain(rest).filter(|(_, often)| often.now > 0).collect();
        let what = Self::beside("reads", over, all.iter().any(|(_, often)| often.before.is_some()));
        let head = Page::default().line(Say::head(Part::From.name(), what));
        if all.is_empty() {
            return Self::or(head, true, "nobody came");
        }
        let page = head.under(Self::table(all.into_iter(), true));
        let page = page.line(Tone::Quiet.say("not said: typed, or out of a mail, an app or a private page"));
        page.line(Tone::Quiet.say("a site has a name here from its second visit on"))
    }

    fn follow(many: u64) -> String {
        format!("{many} {} it", if many == 1 { "follows" } else { "follow" })
    }

    /// How many follow the feed.
    fn feed(over: &Over<'_>) -> Page {
        let feeds = over.feeds();
        let today = Day::of(over.now);
        let past = over.follow(today.on(-Span::default().count()));
        let many = over.follow(today);
        let what = match past {
            0 => Self::follow(many),
            past => format!("{}, {past} did {} days ago", Self::follow(many), Span::default().count()),
        };
        let head = Page::default().line(Say::head(Part::Feed.name(), what)).gap();
        let note = "only services that fetch for many say how many. an app on one computer isn't counted.";
        let rows = Self::table(
            feeds.iter().map(|(name, now)| (Line::from(name.to_string()), Often { now: *now, before: None })),
            false,
        );
        if feeds.is_empty() {
            let empty = "no service has said that anyone follows it";
            return Page::default().line(Say::head(Part::Feed.name(), empty)).line(Tone::Quiet.say(note));
        }
        let bars = over.followed();
        // Over a day or two it says no more than the number above.
        let head = if bars.each.len() < Over::WEEK { head } else { head.chart(Self::chart(&bars, Join::Last)) };
        head.rows(rows).line(Tone::Quiet.say(note))
    }

    /// Addresses that lead nowhere, and how to mend them.
    fn lost(over: &Over<'_>) -> Page {
        let lost = over.lost();
        let what = if over.span == Span::All {
            "addresses that lead nowhere".to_owned()
        } else {
            format!("addresses that lead nowhere, opened {}", over.span.says())
        };
        let wide = lost.iter().map(|astray| Over::sum(&astray.from).to_string().len()).max().unwrap_or_default();
        let row = |Astray { page, from: sources }: &Astray<'_>| {
            let each = sources.iter().map(|(source, count)| {
                let from = match source {
                    Source::Host(Some(host)) => host.to_string(),
                    other => Self::nameless(other).to_owned(),
                };
                format!("{from} {count}")
            });
            let from = each.collect::<Vec<_>>().join(", ");
            let name = page.map_or_else(|| Tone::Quiet.say("any you never had"), |page| page.0.to_string().into());
            [format!("{:>wide$}", Over::sum(sources)).into(), name.into(), Tone::Quiet.say(from).into()]
        };
        let rows = Columns(lost.iter().map(row).collect());
        let page = Page::default().line(Say::head(Part::Lost.name(), what)).under(rows);
        let page = Self::or(page, lost.is_empty(), "none, all is well");
        let own = |(source, _): &(Source<Option<&Host>>, u64)| *source == Source::Own;
        let alias = lost.iter().filter(|astray| !astray.from.iter().all(own)).find_map(|astray| astray.page);
        let alias = alias.map(|page| {
            let mend = Line::from(Tone::Strong.say(format!("{}: [{}]", Key::Aliases, page.0)));
            mend.and(Tone::Quiet.say("  at the top of a post leads them there"))
        });
        let mend = lost.iter().any(|astray| astray.from.iter().any(own));
        let mend = mend.then(|| Tone::Quiet.say("a link on your own page is better mended where it stands").into());
        alias.into_iter().chain(mend).fold(page, Page::line)
    }

    /// What is said of where someone was, when that has no name.
    fn nameless<H>(source: &Source<H>) -> &'static str {
        match source {
            Source::Own => "your own pages",
            Source::Unsaid => "not said",
            Source::Host(_) => "sites without a name here",
        }
    }

    /// The same, and that the time before is beside it.
    fn beside(what: &str, over: &Over<'_>, before: bool) -> String {
        let during = Self::during(what, over.span);
        if before { format!("{during}, and {}", over.span.earlier()) } else { during }
    }

    fn during(what: &str, span: Span) -> String {
        if span == Span::All { format!("all {what}") } else { format!("{what} {}", span.says()) }
    }

    fn or(page: Page, empty: bool, says: &'static str) -> Page {
        if empty { page.line(Tone::Quiet.say(says)) } else { page }
    }
}
