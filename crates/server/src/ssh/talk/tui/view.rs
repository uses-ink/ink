use disk::{Found, Refusal, Step};
use model::{Path, Why};
use show::{Page, Tone};
use tokio::task::block_in_place;
use tui::{Hint, Key, View};

use super::super::say::Say;
use super::numbers::Counted;
use super::site::Fix;
use super::{Tab, Visit};
use crate::door::Computer;
use crate::error::SORRY;
use crate::writers::Invite;

/// What the rows of a page are, in their order.
#[derive(Debug)]
pub enum Items {
    None,
    /// What there is to fix.
    Fixes(Vec<Fix>),
    /// What is in a folder.
    Files(Vec<(Path, Found)>),
    /// What can be undone.
    Changes(Vec<Step>),
    Computers(Vec<Computer>),
    Invites(Vec<Invite>),
    /// What there are numbers of.
    Numbers(Box<Counted>),
}

pub const fn hint(key: Key, shown: &'static str, does: &'static str) -> Hint {
    Hint { key, shown, does }
}

impl Visit<'_> {
    /// Shows a tab from its top.
    pub async fn open(&mut self, tab: Tab) {
        if self.tab != tab {
            self.place = model::Place::Root;
        }
        self.tab = tab;
        self.sought.clear();
        let view = self.view(0).await;
        self.tui.go(tab as usize, view);
    }

    /// Shows the same as it is now, with the same file picked while it is there.
    pub async fn again(&mut self) {
        let kept = self.shown.take();
        let view = self.view(self.tui.pick()).await;
        self.tui.show(view);
        if let Some((path, _)) = kept {
            self.mark(&path);
        }
    }

    async fn view(&mut self, pick: usize) -> View {
        self.items = Items::None;
        let page = match self.tab {
            Tab::Site => self.front().await,
            Tab::Files => self.folder().await,
            Tab::Stats => self.numbers(),
            Tab::History => match block_in_place(|| self.desk.inbox.history()) {
                Ok(steps) => {
                    let page = self.talk.picked(&steps);
                    self.items = Items::Changes(steps);
                    page
                }
                Err(error) => Self::refused(&error),
            },
            Tab::Keys => match block_in_place(|| self.talk.door.computers(self.account)) {
                Ok(all) => {
                    let page = self.talk.computers(self.account, &all);
                    self.items = Items::Computers(all);
                    page
                }
                Err(why) => Page::default().line(Say::cross(why)),
            },
            Tab::Invites => match self.talk.unused(self.desk) {
                Some(invites) => {
                    let page = self.talk.gifts(self.desk, &invites);
                    self.items = Items::Invites(invites);
                    page
                }
                None => Self::broken(),
            },
        };
        View { page, side: self.side(pick), hints: self.hints(pick) }
    }

    /// Shows what belongs to the picked row.
    pub fn picked(&mut self) {
        let pick = self.tui.pick();
        let side = self.side(pick);
        self.tui.beside(side, self.hints(pick));
    }

    /// What can be done with a row: no key is told that could only be refused.
    pub fn hints(&self, pick: usize) -> Vec<Hint> {
        const RENAME: Hint = hint(Key::Char('r'), "r", "rename");
        const LINK: Hint = hint(Key::Char('c'), "c", "copy link");
        match (&self.items, self.tab) {
            (_, Tab::Files) => self.file_hints(pick),
            (Items::Fixes(_), _) => {
                let open = hint(Key::Enter, "enter", "open");
                [Some(open), self.editable(), Some(LINK)].into_iter().flatten().collect()
            }
            (_, Tab::Site) => vec![LINK],
            (Items::Numbers(_), _) => {
                let (_, next) = self.span.next();
                vec![hint(Key::Enter, "enter", "open"), hint(Key::Char('t'), "t", next)]
            }
            (Items::Changes(steps), _) if !steps.is_empty() => vec![hint(Key::Char('u'), "u", "undo up to here")],
            (Items::Computers(all), _) => {
                let add = (!self.talk.door.full(all.len())).then_some(hint(Key::Char('a'), "a", "add one"));
                // The one they are on stays in.
                let another = all.get(pick).or(all.last()).is_some_and(|one| !self.account.holds(&one.key));
                let remove = another.then_some(hint(Key::Char('d'), "d", "remove"));
                add.into_iter().chain([RENAME]).chain(remove).collect()
            }
            (Items::Invites(invites), _) if !invites.is_empty() => vec![hint(Key::Char('c'), "c", "copy")],
            _ => Vec::new(),
        }
    }

    /// What there is to see of a row, or of the last one when there are fewer.
    pub fn side(&mut self, pick: usize) -> Option<Page> {
        fn of<T>(all: &[T], pick: usize) -> Option<&T> {
            all.get(pick).or(all.last())
        }
        let file = match &self.items {
            Items::Files(files) => of(files, pick).map(|(path, _)| path.clone()),
            Items::Fixes(fixes) => of(fixes, pick).and_then(|fix| fix.name.parse().ok()),
            _ => None,
        };
        self.fetched = false;
        // Looked at before it is read, so that a change in between is told.
        self.shown = file.map(|path| {
            let found = self.found(&path);
            (path, found)
        });
        match &self.items {
            Items::None => None,
            Items::Fixes(fixes) => of(fixes, pick).map(|fix| self.mend_at(fix)),
            Items::Files(files) => of(files, pick).map(|(path, found)| self.look(path, found.folder)),
            Items::Changes(steps) => of(steps, pick).map(|step| self.talk.change(pick.min(steps.len() - 1), step)),
            Items::Numbers(counted) => of(&counted.rows, pick).map(|about| self.figures(counted, about)),
            Items::Computers(all) => of(all, pick).map(|one| self.talk.computer(self.account, one)),
            Items::Invites(invites) => of(invites, pick).map(|invite| {
                let page = Page::default().line(Tone::Quiet.say("send this to a friend")).gap();
                self.talk.gift(invite).into_iter().fold(page, |page, line| page.line(Tone::Strong.say(line)))
            }),
        }
    }

    pub(super) fn refused(error: &exn::Exn<disk::Error>) -> Page {
        tracing::debug!(error = %Why::of(error), "a folder could not be shown");
        Page::default().line(Say::cross(Refusal::of(error)))
    }

    pub(super) fn broken() -> Page {
        Page::default().line(Say::cross(SORRY))
    }
}
