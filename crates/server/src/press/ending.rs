//! What a writer is told once their site is made, or not.

use std::time::Duration;

use jiff::Timestamp;
use model::{Filing, Handle, Route, Size, Sole, Visible, Why};
use show::glyph;
use show::{Line, Tone};

use super::hand::Done;
use super::{Desk, Press, Told};
use crate::took::ms;

impl Press {
    /// What a writer is told of a build that ended by itself, if there is anything: one for the pictures alone may say
    /// nothing new.
    pub(super) fn told(
        &self,
        desk: &Desk,
        mut done: Done,
        again: bool,
        lost: bool,
        (took, waited): (Duration, Duration),
    ) -> Option<Told> {
        if done.live {
            self.expect(desk, &mut done.report, done.next);
        }
        let (took_ms, waited_ms, wants) = (ms(took), ms(waited), desk.photos.large());
        tracing::info!(handle = %desk.handle, live = done.live, took_ms, waited_ms, wants, "built");
        let lost = lost && done.live;
        if again && done.live {
            return (!done.report.is_empty()).then_some(Told {
                report: done.report,
                end: Vec::new(),
                took: None,
                live: true,
                lost,
                more: true,
                sole: None,
                files: Filing::default(),
            });
        }
        let more = done.live && desk.photos.telling();
        let mut address_took = None;
        let end = match (self.shown(&desk.handle).filter(|_| done.live), &done.sole) {
            // The address of the site would read as if it were there.
            (Some(_), Some(Sole::Off(path))) => {
                let name = Visible::line(path.as_str());
                vec![Line::from(Tone::Bad.sign(glyph::WRONG)).and(format!(" {name} is not on your site"))]
            }
            // The report has said what to do about it, at its end.
            (Some(_), Some(Sole::Key(_))) => Vec::new(),
            (Some(address), sole) => {
                let route =
                    if let Some(Sole::At(route) | Sole::Draft(route)) = sole { route.clone() } else { Route::home() };
                let home = address.at(&route);
                let site = Tone::Ink.say(home.to_string()).to(home);
                address_took = Some(took);
                std::iter::once(Line::from(site)).chain(desk.photos.waiting()).collect()
            }
            // Broken settings are told of first, and more than this.
            (None, _) if done.files.files.first().is_some_and(|file| file.held().is_some()) => Vec::new(),
            (None, _) => vec![Tone::Odd.say("your site is as it was").into()],
        };
        let end = end.into_iter().chain(Self::past(desk)).chain(self.quiet(&desk.handle)).collect();
        let took = address_took;
        Some(Told { report: done.report, end, took, live: done.live, lost, more, sole: done.sole, files: done.files })
    }

    /// What a writer is told whose folder holds more than it may, which the host has made smaller.
    fn past(desk: &Desk) -> Option<Line> {
        let (held, room) = (desk.inbox.held(), desk.inbox.room());
        let said = format!(
            "your folder holds {} in {} files and folders, and may hold {} in {}. it goes on your site as it is, but \
             cannot grow: delete something to add more",
            Size(held.bytes),
            held.files,
            Size(room.total_bytes),
            room.files
        );
        held.past(room).then(|| Tone::Odd.say(said).into())
    }

    /// That their own domain is not as it was, which they may hear nowhere else.
    fn quiet(&self, handle: &Handle) -> Option<Line> {
        let tie = tokio::task::block_in_place(|| self.proof()?.fronts.known(handle))?.tie?;
        let what = tie.trouble()?;
        Some(Line::from(Tone::Odd.say(format!("{} {what}. domain says why", tie.name.shown()))))
    }

    /// Keeps when the next post that waits is due, and says so in the report when that fails.
    fn expect(&self, desk: &Desk, report: &mut String, next: Option<Timestamp>) {
        if let Err(error) = tokio::task::block_in_place(|| self.await_next(&desk.handle, next)) {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a post that waits will not come by itself");
            if next.is_some() {
                report.push_str("a post that waits will not come by itself: send anything on its day\n");
            }
        }
    }
}
