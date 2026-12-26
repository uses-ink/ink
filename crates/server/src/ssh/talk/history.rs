use std::num::NonZeroUsize;
use std::sync::Arc;

use disk::Step;
use model::{Visible, Why};
use russh::Error;
use show::{Columns, Line, Page, Tone, Words};
use tokio::task::block_in_place;

use super::Talk;
use super::say::{End, Say};
use crate::press::Desk;
use crate::ssh::ask::Verb;
use crate::took::Ago;

impl Talk {
    /// The most files that are named of one change.
    const NAMED: usize = 3;
    /// The most that are named of one that is looked at alone.
    const ALL: usize = 500;
    /// How many changes are shown among other things.
    const LATEST: usize = 5;

    /// Puts the folder back to what it was before its last changes.
    pub(super) async fn undo(&self, desk: &Arc<Desk>, steps: NonZeroUsize) -> Result<End, Error> {
        // What is taken back is known only before. That it cannot be read is said by what follows.
        let before = block_in_place(|| desk.inbox.history()).unwrap_or_default();
        match block_in_place(|| desk.inbox.undo(steps)) {
            Ok(true) => {
                let taken = before.iter().take(steps.get());
                let page = taken.fold(
                    Page::default().line(Say::done("taken back; undo again to have it back".into())).gap(),
                    |page, step| {
                        page.line(Line::from(Tone::Quiet.say(self.ago(step))).and("  ").then(Self::told(step)))
                    },
                );
                let page = match block_in_place(|| desk.inbox.further(steps)) {
                    Ok(Some(further)) => {
                        let typed = self.say.typed(Verb::Undo, &[&further.to_string()]);
                        page.gap().line(Line::from(Tone::Quiet.say("for one more step back: ")).then(typed))
                    }
                    Ok(None) => page,
                    Err(error) => {
                        tracing::warn!(handle = %desk.handle, error = %Why::of(&error), "a history could not be read");
                        page
                    }
                };
                // The folder is another by now, so it is built even for one who is gone and cannot be told.
                let told = self.say.aside(&self.say.set(&page)).await;
                let end = self.publish(desk).await;
                told.and(end)
            }
            Ok(false) if steps == NonZeroUsize::MIN => self.say.no("there is nothing to undo yet").await,
            Ok(false) => {
                self.say.no(format!("only {} changes can be undone", before.len())).await?;
                self.say.note(self.say.typed(Verb::History, &[]).and(Tone::Quiet.say("  shows them"))).await?;
                Ok(End::Failed)
            }
            Err(error) => self.refused(&error).await,
        }
    }

    /// Says what was changed lately, each change with the number that undoes it and all after it.
    pub(super) async fn history(&self, desk: &Arc<Desk>) -> Result<End, Error> {
        let steps = match block_in_place(|| desk.inbox.history()) {
            Ok(steps) => steps,
            Err(error) => return self.refused(&error).await,
        };
        let ask = |words: &[&str], does: &'static str| Say::ask(Verb::Undo, words, Tone::Quiet.say(does));
        // One alone needs no number.
        let mut asks = vec![ask(&[], "take the last one back")];
        asks.extend((steps.len() > 1).then(|| ask(&["2"], "take the last two back")));
        let page = Self::changes(&steps, |steps| Page::default().picks(self.numbered(steps)));
        self.say.page(&if steps.is_empty() { page } else { self.say.asks(page, asks) }).await
    }

    /// The same as a page, whose rows `listed` sets.
    pub(super) fn changes(steps: &[Step], listed: impl FnOnce(&[Step]) -> Page) -> Page {
        if steps.is_empty() {
            let then = "send a file: each change shows here, and can be taken back";
            return Page::default().line(Say::head("history", "nothing has changed yet")).line(Tone::Quiet.say(then));
        }
        Page::default().line(Say::head("history", "what changed, the last first")).then(listed(steps))
    }

    /// The same for one who moves around in it, and undoes the row they are on: no number is typed, so none is told.
    pub(super) fn picked(&self, steps: &[Step]) -> Page {
        Self::changes(steps, |steps| Page::default().listed(self.rows(steps)))
    }

    /// The first of them, for one who looks at all there is; none when there are none.
    pub(super) fn latest(&self, steps: &[Step]) -> Option<Page> {
        let first = steps.get(..steps.len().min(Self::LATEST)).filter(|steps| !steps.is_empty())?;
        Some(Page::default().line(Say::head("history", "what changed last")).gap().brief(self.rows(first)))
    }

    /// All of one change, which so many came after.
    pub(super) fn change(&self, after: usize, step: &Step) -> Page {
        let named = step.changes.iter().take(Self::ALL);
        // One cell, so that a mark never stands on a line without its name.
        let rows =
            named.map(|(change, place)| [Line::from(Words::mark(*change)).and(" ").and(Visible::line(place.as_str()))]);
        let undo = match after {
            0 => "undo takes this back".to_owned(),
            1 => "undo takes this back, and the one after it".to_owned(),
            after => format!("undo takes this back, and the {after} after it"),
        };
        let page = Page::default().line(Tone::Strong.say(self.ago(step))).gap().rows(Columns(rows.collect()));
        let page = match step.changes.len().saturating_sub(Self::ALL) {
            0 => page,
            more => page.line(Tone::Quiet.say(format!("and {more} more"))).gap(),
        };
        page.line(Tone::Quiet.say(undo))
    }

    fn ago(&self, step: &Step) -> String {
        let now = self.press.now();
        Ago(now.duration_since(step.at.try_into().unwrap_or(now))).to_string()
    }

    /// When each was and what it did.
    fn rows(&self, steps: &[Step]) -> Columns<2> {
        let row = |step| [Tone::Quiet.say(self.ago(step)).into(), Self::told(step)];
        Columns(steps.iter().map(row).collect())
    }

    /// The same with the number that undoes each.
    fn numbered(&self, steps: &[Step]) -> Columns<3> {
        let wide = steps.len().to_string().len();
        let row = |(n, step): (usize, &Step)| {
            [format!("{:>wide$}", n + 1).into(), Tone::Quiet.say(self.ago(step)).into(), Self::told(step)]
        };
        Columns(steps.iter().enumerate().map(row).collect())
    }

    /// What one change did, in a line: where it has not the room, it names fewer of its files and counts more.
    fn told(step: &Step) -> Line {
        let fewer = (1..Self::NAMED.min(step.changes.len())).rev();
        fewer.fold(Self::naming(step, Self::NAMED), |line, most| line.or(Self::naming(step, most)))
    }

    /// The first `most` files of a change, and how many it has beside them.
    fn naming(step: &Step, most: usize) -> Line {
        let named = step.changes.iter().take(most).enumerate();
        let line = named.fold(Line::default(), |line, (n, (change, place))| {
            let line = if n > 0 { line.and("  ") } else { line };
            line.and(Words::mark(*change)).and(" ").and(place.as_str().to_owned())
        });
        match step.changes.len().saturating_sub(most) {
            0 if step.changes.is_empty() => Tone::Quiet.say("no file").into(),
            0 => line,
            more => line.and(Tone::Quiet.say(format!("  and {more} more")).whole()),
        }
    }
}
