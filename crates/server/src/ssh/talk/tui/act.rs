use std::collections::BTreeMap;

use disk::{Found, Step};
use model::{Path, Place};
use russh::Error;
use russh::keys::HashAlg;
use show::{Line, Tone};
use strum::VariantArray as _;
use tokio::sync::watch::Receiver;
use tokio::task::block_in_place;
use tui::{Did, Key, Tui};

use super::super::say::Say;
use super::view::Items;
use super::{Tab, Visit};
use crate::keys::Which;

/// What someone is asked about, and is done once they answer.
#[derive(Debug)]
pub enum Pending {
    /// As it was when they were asked, and so with all of these: another connection may change it meanwhile.
    /// A folder's own date says nothing of what is further down: all that was under it then, as far as it could be read.
    Delete(Path, Found, Option<BTreeMap<Path, Found>>),
    Move(Path, Found),
    /// This change, and all after it.
    Undo(Vec<Step>),
    /// Which computer is let in: the code it shows is asked for.
    Add,
    Call(Which),
    Shut(Which),
}

impl Visit<'_> {
    /// Does what these keys are for, one after the other; `true` when they leave.
    pub(super) async fn typed(&mut self, keys: Vec<Key>, news: &mut Receiver<u64>) -> Result<bool, Error> {
        let mut keys = keys.into_iter().peekable();
        while let Some(key) = keys.next() {
            let before = *news.borrow();
            if key == Key::Escape && self.reread().await {
                continue;
            }
            if self.press(key, keys.peek().copied()).await? {
                return Ok(true);
            }
            // Their own is shown already. What came with it from another computer is not.
            if std::mem::take(&mut self.changed) && *news.borrow() <= before + 1 {
                news.mark_unchanged();
            }
        }
        self.tell();
        Ok(false)
    }

    /// Does what a key is for; `true` when they leave.
    async fn press(&mut self, key: Key, next: Option<Key>) -> Result<bool, Error> {
        match self.tui.press_before(key, next) {
            Did::Nothing => {}
            Did::Tab(tab) => {
                if let Some(tab) = Tab::VARIANTS.get(tab) {
                    self.open(*tab).await;
                }
            }
            Did::Picked => self.picked(),
            Did::Find(text) => {
                self.sought = text;
                self.shown = None;
                self.tui.choose(0);
                self.again().await;
            }
            Did::Act(key) => self.act(key).await?,
            Did::Up => self.up().await,
            Did::Gave(text) => self.gave(&text).await,
            Did::Sure => self.sure().await,
            Did::Dropped => {
                // What they went into was only there for the question.
                if matches!(self.pending.take(), Some(Pending::Add)) {
                    self.tui.back();
                }
                self.again().await;
            }
            Did::Leave => return Ok(true),
        }
        Ok(false)
    }

    /// Does what a key of the hints is for, about the row that is picked.
    pub async fn act(&mut self, key: Key) -> Result<(), Error> {
        let pick = self.tui.pick();
        match (&self.items, key) {
            (_, Key::Escape) => self.up().await,
            (Items::Files(_) | Items::Fixes(_) | Items::None, Key::Char('c')) => self.copy_address().await?,
            (Items::Files(_) | Items::Fixes(_), Key::Char('e')) => self.lines().await?,
            (Items::Numbers(_), Key::Char('t')) => {
                (self.span, _) = self.span.next();
                self.again().await;
            }
            (Items::Fixes(_) | Items::Numbers(_), _) => self.tui.enter(),
            (Items::Files(files), key) => {
                if key == Key::Char('/') {
                    self.tui.find();
                    return Ok(());
                }
                let Some((path, found)) = files.get(pick).cloned() else { return Ok(()) };
                match key {
                    Key::Enter if !found.folder => self.tui.enter(),
                    Key::Enter => {
                        self.place = Place::At(path);
                        self.open(Tab::Files).await;
                    }
                    Key::Char('r') => {
                        self.tui.ask("its new name", path.as_str());
                        self.pending = Some(Pending::Move(path, found));
                    }
                    _ => {
                        self.doubt("delete ", path, found);
                    }
                }
            }
            (Items::Changes(steps), _) => {
                let steps: Vec<Step> = steps.iter().take(pick + 1).cloned().collect();
                let what =
                    if pick == 0 { "the last change".to_owned() } else { format!("the last {} changes", steps.len()) };
                self.tui.sure(Self::about("take back ", &what, "?"));
                self.pending = Some(Pending::Undo(steps));
            }
            (Items::Computers(_), Key::Char('a')) => {
                let page = self.talk.how(&self.account.handle, Tone::Quiet.say("below").into(), None);
                self.tui.beside(Some(page), self.hints(pick));
                self.tui.enter();
                self.tui.ask("the code it shows", "");
                self.pending = Some(Pending::Add);
            }
            (Items::Computers(all), key) => {
                let Some(one) = all.get(pick) else { return Ok(()) };
                let (name, print) = (&one.label.name, Which::Print(one.key.fingerprint(HashAlg::Sha256)));
                if key == Key::Char('r') {
                    self.tui.ask("its new name", name.as_str());
                    self.pending = Some(Pending::Call(print));
                } else {
                    self.tui.sure(Self::about("remove ", name.as_str(), "?"));
                    self.pending = Some(Pending::Shut(print));
                }
            }
            (Items::Invites(invites), _) => {
                if let Some(invite) = invites.get(pick) {
                    self.talk.say.reply(&Tui::copy(&self.talk.gift(invite).join("\n"))).await?;
                    self.tui.say(Say::done("asked your terminal to copy the invite, and how to use it".into()));
                }
            }
            (Items::None, _) => {}
        }
        Ok(())
    }

    /// Asks whether this is to go, as it is now.
    pub(super) fn doubt(&mut self, asks: &str, path: Path, found: Found) {
        let under = found.folder.then(|| block_in_place(|| self.desk.inbox.under(&path)).ok()).flatten();
        self.tui.sure(Self::about(asks, path.as_str(), "?"));
        self.pending = Some(Pending::Delete(path, found, under));
    }

    /// Back to the folder this one, or this file, is in, with the row they came from picked.
    pub async fn up(&mut self) {
        if !self.sought.is_empty() {
            return self.open(self.tab).await;
        }
        let Place::At(from) = std::mem::replace(&mut self.place, Place::Root) else { return };
        self.place = from.parent().map_or(Place::Root, Place::At);
        self.open(Tab::Files).await;
        self.mark(&from);
    }

    /// Picks the row of a file, if it is among those that are shown.
    pub fn mark(&mut self, path: &Path) {
        let row = match &self.items {
            Items::Files(files) => files.iter().position(|(other, _)| other == path),
            Items::Fixes(fixes) => fixes.iter().position(|fix| fix.name == path.as_str()),
            _ => None,
        };
        if let Some(row) = row {
            self.pick(row);
        }
    }

    /// Picks a row, with what belongs to it beside it.
    pub fn pick(&mut self, row: usize) {
        self.tui.choose(row);
        self.picked();
    }

    /// Words about something that has a name.
    pub(super) fn about(before: &str, name: &str, after: &'static str) -> Line {
        Line::from(before.to_owned()).and(Tone::Strong.say(name.to_owned())).and(after)
    }
}
