use disk::{Found, Step};
use model::{Path, Place};
use russh::Error;
use russh::keys::HashAlg;
use show::{Line, Tone};
use tui::{Key, Tui};

use super::super::say::Say;
use super::view::Items;
use super::{Tab, Visit};
use crate::door::Shut;
use crate::keys::Which;

/// What someone is asked about, and is done once they answer.
#[derive(Debug)]
pub enum Pending {
    /// As it was when they were asked, and so with all of these: another connection may change it meanwhile.
    Delete(Path, Found),
    Move(Path, Found),
    /// This change, and all after it.
    Undo(Vec<Step>),
    /// Which computer is let in: the code it shows is asked for.
    Add,
    Call(Which),
    Shut(Which),
}

impl Visit<'_> {
    /// Does what a key of the hints is for, about the row that is picked.
    pub async fn act(&mut self, key: Key) -> Result<(), Error> {
        let pick = self.tui.pick();
        match (&self.items, key) {
            (_, Key::Escape) => self.up().await,
            (Items::Files(_) | Items::Fixes(_) | Items::None, Key::Char('c')) => self.copy_address().await?,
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
                        self.tui.sure(Self::about("delete ", path.as_str(), "?"));
                        self.pending = Some(Pending::Delete(path, found));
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
                self.tui.beside(Some(page));
                self.tui.enter();
                self.tui.ask("the code it shows", "");
                self.pending = Some(Pending::Add);
            }
            (Items::Computers(all), key) => {
                let Some(one) = all.get(pick) else { return Ok(()) };
                let (name, print) = (&one.label.name, Which::Print(one.key.fingerprint(HashAlg::Sha256)));
                if key == Key::Char('d') && self.account.holds(&one.key) {
                    // Nothing to be sure of.
                    self.tui.say(Say::cross(Shut::Used));
                } else if key == Key::Char('r') {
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
        if let Items::Files(files) = &self.items
            && let Some(row) = files.iter().position(|(other, _)| other == path)
        {
            self.pick(row);
        }
    }

    /// Picks a row, with what belongs to it beside it.
    pub fn pick(&mut self, row: usize) {
        self.tui.choose(row);
        let side = self.side(self.tui.pick());
        self.tui.beside(side);
    }

    /// Words about something that has a name.
    pub(super) fn about(before: &str, name: &str, after: &'static str) -> Line {
        Line::from(before.to_owned()).and(Tone::Strong.say(name.to_owned())).and(after)
    }
}
