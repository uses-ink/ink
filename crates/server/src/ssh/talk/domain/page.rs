//! The screens of a writer's domain: what is so, and the one thing to do next.

use std::net::IpAddr;
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use model::Front;
use show::{Columns, Line, Page, Tone};
use tokio::task::block_in_place;

use super::super::Talk;
use super::super::say::Say;
use crate::front::{Found, Kind, Proof, Record, State, Tie};
use crate::press::Desk;
use crate::ssh::ask::{Change, Verb};

impl Talk {
    /// How a writer's domain stands, from what is kept: none where there are none, or it cannot be read. The terminal
    /// shows the same page.
    pub(in crate::ssh::talk) async fn domain_page(&self, desk: &Desk) -> Option<Page> {
        let proof = self.press.proof()?;
        let handle = &desk.handle;
        let book = block_in_place(|| proof.fronts.known(handle))?;
        let page = Page::default();
        let Some(tie) = &book.tie else {
            let own = self.press.address(handle).map_or_else(|| handle.to_string(), |site| site.name());
            let add = self.say.typed(Verb::Domain, &[&Change::Add.to_string(), "blog.example.com"]);
            return Some(page.line(Say::head("domain", format!("your site is at {own}"))).gap().line(add));
        };
        let mut page = self.tie_page(page, desk, proof, tie).await;
        if let Some(next) = &book.next {
            page = self.tie_page(page.gap(), desk, proof, next).await;
        }
        Some(page)
    }

    async fn tie_page(&self, page: Page, desk: &Desk, proof: &Proof, tie: &Tie) -> Page {
        let name = tie.name.shown();
        let host = self.door.host();
        let says = tie.found.as_ref().map(|found| found.says(&tie.name, &proof.caa(), host));
        let again = self.say.typed(Verb::Domain, &[]).and(Tone::Quiet.say("  checks again"));
        match tie.state {
            // Nothing a writer can do to a record changes this.
            _ if tie.found == Some(Found::Off) => {
                let page = page.line(Say::head("domain", name)).gap();
                says.into_iter().fold(page, |page, says| page.line(Tone::Odd.say(says)))
            }
            State::Live => self.live_page(page, desk, proof, tie).await,
            State::Waiting => {
                let page = page.line(Say::head("domain", format!("{name} is not there yet"))).gap();
                let page = says.into_iter().fold(page, Page::line);
                self.wanted(page, desk, proof, &tie.name).await.line(again)
            }
            State::Quiet => {
                let page = page.line(Say::head("domain", format!("{name} {}", Tie::QUIET))).gap();
                let page = says.into_iter().fold(page, |page, says| page.line(Tone::Odd.say(says)));
                let page = self.wanted(page, desk, proof, &tie.name).await;
                let until =
                    tie.idle().map(|since| format!("yours to fix until {}", Self::day(since, proof.rules.grace)));
                until.into_iter().fold(page, |page, until| page.line(Tone::Quiet.say(until))).line(again)
            }
            State::Taken => {
                let page = page.line(Say::head("domain", name)).gap();
                says.into_iter().fold(page, |page, says| page.line(Tone::Odd.say(says)))
            }
        }
    }

    async fn live_page(&self, page: Page, desk: &Desk, proof: &Proof, tie: &Tie) -> Page {
        let handle = &desk.handle;
        let own = self.press.address(handle).map_or_else(|| handle.to_string(), |site| site.name());
        let page = page.line(Say::done(Line::from(self.site(handle)).and(" is your site")));
        let mut page = page.line(Tone::Quiet.say(format!("  {own} shows it too")));
        // What is wrong with it comes first, and alone.
        if let Some(found) = tie.found.as_ref().filter(|found| **found != Found::Silent) {
            let says = found.says(&tie.name, &proof.caa(), self.door.host());
            let fix =
                format!("fix it within {}, or ink stops showing your site there", Self::span(proof.rules.patience));
            let page = self.wanted(page.gap().line(Tone::Odd.say(says)), desk, proof, &tie.name).await;
            let again = self.say.typed(Verb::Domain, &[]).and(Tone::Quiet.say("  checks again"));
            return page.line(Tone::Odd.say(fix)).line(again);
        }
        let Some(twin) = tie.name.twin().filter(|twin| !twin.bare() || proof.rules.bare) else { return page };
        if tie.twin {
            return page.line(Tone::Quiet.say(format!("  {} redirects there", twin.shown())));
        }
        page = page.gap().line(Tone::Quiet.say(format!("for {} too, add", twin.shown())));
        let mut records = proof.records(handle, &twin);
        records.truncate(if twin.bare() { 2 } else { 1 });
        page.under(Self::listed(&records))
    }

    /// The records to make for a name, and what a form may want otherwise.
    pub(super) async fn wanted(&self, page: Page, desk: &Desk, proof: &Proof, name: &Front) -> Page {
        let records = proof.records(&desk.handle, name);
        let page = page.under(Self::listed(&records));
        if !name.bare() {
            let label = format!("some forms want only {} as the name", name.label());
            return page.line(Tone::Quiet.say(label)).gap();
        }
        let addresses: Vec<String> = proof.addresses(&desk.handle).await.iter().map(IpAddr::to_string).collect();
        let mut page = page.line(Tone::Quiet.say("some forms want @ for your name itself"));
        if !addresses.is_empty() {
            let numbers = format!("no ALIAS there? use A and AAAA records with {}", addresses.join(" and "));
            page = page.line(Tone::Quiet.say(numbers));
        }
        if let Some(twin) = name.twin() {
            page = page.line(Tone::Quiet.say(format!("www is optional: {} then redirects here", twin.shown())));
        }
        if records.iter().any(|record| record.kind == Kind::Caa) {
            let caa = format!(
                "CAA is optional. it binds every name under {name}: what you host elsewhere there then needs its own"
            );
            page = page.line(Tone::Quiet.say(caa));
        }
        page.gap()
    }

    fn listed(records: &[Record]) -> Columns<3> {
        let head = ["type", "name", "value"].map(|head| Line::from(Tone::Quiet.say(head)));
        let row = |record: &Record| {
            [
                Line::from(record.kind.to_string()),
                Tone::Strong.say(record.name.clone()).into(),
                Tone::Strong.say(record.value.clone()).into(),
            ]
        };
        Columns(std::iter::once(head).chain(records.iter().map(row)).collect())
    }

    /// The day that is `long` after then, where ink counts days.
    fn day(then: Timestamp, long: Duration) -> String {
        let end = jiff::SignedDuration::try_from(long).ok().and_then(|long| then.checked_add(long).ok());
        TimeZone::UTC.to_datetime(end.unwrap_or(Timestamp::MAX)).date().strftime("%B %-d, %Y").to_string()
    }

    /// A time as one says it: in hours when it is that long, else in minutes.
    fn span(long: Duration) -> String {
        let (count, unit) =
            if long.as_secs() >= 3600 { (long.as_secs() / 3600, "hour") } else { (long.as_secs() / 60, "minute") };
        if count == 1 { format!("1 {unit}") } else { format!("{count} {unit}s") }
    }
}
