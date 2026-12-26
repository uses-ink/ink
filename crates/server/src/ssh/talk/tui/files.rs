use std::collections::BTreeMap;

use disk::Found;
use model::{Address, Code, Fate, Filed, Path, Place, Route, Visible};
use russh::Error;
use show::{Columns, Line, Page, Tone, Words};
use tokio::task::block_in_place;
use tui::{Hint, Key, Tui};

use super::super::say::Say;
use super::view::{Items, hint};
use super::{Tab, Visit};

/// The files tab: each with what became of it and where it is.
impl Visit<'_> {
    pub(super) async fn folder(&mut self) -> (Page, Vec<Hint>) {
        self.stood().await;
        let (page, linked) = self.files();
        let within = self.place != Place::Root || !self.sought.is_empty();
        let up = within.then_some(hint(Key::Escape, "esc", "back"));
        let some = matches!(&self.items, Items::Files(files) if !files.is_empty());
        let open = some.then_some(hint(Key::Enter, "enter", "open"));
        // The way back comes early: a small screen keeps the first keys.
        let mut hints: Vec<Hint> = open.into_iter().chain(up).collect();
        if some {
            hints.extend([
                hint(Key::Char('r'), "r", "rename"),
                hint(Key::Char('d'), "d", "delete"),
                hint(Key::Char('/'), "/", "find"),
            ]);
            hints.extend(linked.then_some(hint(Key::Char('c'), "c", "copy link")));
        }
        (page, hints)
    }

    /// What the last build said of each file, by its name.
    pub(super) fn filed(&self) -> BTreeMap<&str, &Filed> {
        let told = self.stood.told();
        told.map(|told| told.files.files.iter().map(|file| (file.name.as_str(), file)).collect()).unwrap_or_default()
    }

    /// What it said of one, looked for without listing all again: this is asked for every key.
    pub(super) fn said_of(&self, path: &Path) -> Option<&Filed> {
        self.stood.told()?.files.files.iter().find(|file| file.name == path.as_str())
    }

    /// The address a file has, if it has one.
    pub(super) fn route(file: &Filed) -> Option<&Route> {
        match &file.fate {
            Fate::Published(_, route) | Fate::Draft(Some(route)) => Some(route),
            _ => None,
        }
    }

    /// Where their site is read: at their own domain, once that leads here.
    fn lives(&self) -> Option<Address> {
        block_in_place(|| self.talk.press.shown(&self.desk.handle))
    }

    /// The address of a page, as a link to it.
    pub(super) fn link(&self, route: &Route) -> Words {
        match self.lives().map(|site| site.at(route)) {
            Some(address) => Tone::Ink.say(address.to_string()).to(address),
            None => Tone::Ink.say(route.to_string()),
        }
    }

    /// What is in the folder that is open, or all that is found; and whether any of it has an address.
    fn files(&mut self) -> (Page, bool) {
        let inbox = &self.desk.inbox;
        let finding = !self.sought.is_empty();
        let found = block_in_place(|| {
            if !finding {
                let inside = |(name, found): (String, Found)| Some((self.place.inside(&name).ok()?, name, found));
                return Ok(inbox.list(&self.place)?.into_iter().filter_map(inside).collect::<Vec<_>>());
            }
            let sought = self.sought.to_lowercase();
            let named = inbox.all()?.into_iter().filter(|(path, _)| path.as_str().to_lowercase().contains(&sought));
            Ok(named.map(|(path, found)| (path.clone(), path.as_str().to_owned(), found)).collect())
        });
        let list = match found {
            Ok(list) => list,
            Err(error) => return (Self::refused(&error), false),
        };
        let about = match &self.place {
            _ if finding && list.is_empty() => format!("none is called {}", Visible::line(&self.sought)),
            _ if finding => format!("called {}", Visible::line(&self.sought)),
            Place::Root if list.is_empty() => "nothing is in it yet".to_owned(),
            Place::Root => self.all_sent(),
            Place::At(path) => Visible::line(path.as_str()),
        };
        let (filed, site) = (self.filed(), self.lives());
        let mut linked = false;
        let rows = list.iter().map(|(path, name, found)| {
            let file = filed.get(path.as_str()).copied();
            linked |= file.and_then(Self::route).is_some();
            Self::row(name, *found, file, site.as_ref())
        });
        let rows = Columns(rows.collect());
        let mut page = Page::default().line(Say::head("files", about)).listed(rows);
        if list.is_empty() {
            page = match (finding, &self.place) {
                (true, _) => page.line(Tone::Quiet.say("esc shows all of them")),
                (false, Place::Root) => page.gap().then(self.talk.first_steps()),
                (false, Place::At(_)) => page.line(Tone::Quiet.say("esc goes back")),
            };
        }
        self.items = Items::Files(list.into_iter().map(|(path, _, found)| (path, found)).collect());
        (page, linked)
    }

    /// The head of the whole list, which says so when the host has no room to tell what became of each.
    fn all_sent(&self) -> String {
        match self.stood.told().map_or(0, |told| told.files.left) {
            0 => "all you sent".to_owned(),
            left => format!("all you sent, {left} without word of what became of them"),
        }
    }

    /// A file's name, what became of it and its address; a folder has a slash and no more.
    fn row(name: &str, found: Found, file: Option<&Filed>, site: Option<&Address>) -> [Line; 3] {
        let slash = if found.folder { "/" } else { "" };
        let name = Line::from(format!("{}{slash}", Visible::line(name)));
        let became = file.map_or_else(Line::default, |file| match &file.fate {
            Fate::Skipped(Code::FileKey) => Tone::Bad.say("private key").into(),
            fate @ Fate::Skipped(_) => Tone::Odd.say(fate.word()).into(),
            fate => Tone::Quiet.say(fate.word()).into(),
        });
        let route = file.and_then(Self::route);
        let at = route.map_or_else(Line::default, |route| {
            // A list of addresses is read, so it has no colour: it still leads there.
            let words = Words::from(route.as_str().to_owned());
            site.map_or_else(|| words.clone(), |site| words.clone().to(site.at(route))).into()
        });
        [name, became, at]
    }

    /// Has their terminal put the address of what is picked on the clipboard, and says that it was asked to: ink cannot tell
    /// whether it did.
    pub(super) async fn copy_address(&mut self) -> Result<(), Error> {
        let route = if self.tab == Tab::Files {
            let Items::Files(files) = &self.items else { return Ok(()) };
            let Some((path, _)) = files.get(self.tui.pick()) else { return Ok(()) };
            let told = self.said_of(path);
            let Some(route) = told.and_then(Self::route) else {
                let name = Visible::line(path.as_str());
                // What the list had no room for is not known, which is not to have none.
                let cut = told.is_none() && self.stood.told().is_some_and(|told| told.files.left > 0);
                self.tui.say(Say::cross(if cut {
                    format!("too many files to tell: ink does not say where {name} is")
                } else {
                    format!("{name} has no address of its own")
                }));
                return Ok(());
            };
            route.clone()
        } else {
            Route::home()
        };
        let link = self.link(&route);
        self.talk.say.reply(&Tui::copy(link.text())).await?;
        let asked = Line::from("asked your terminal to copy ").and(link);
        self.tui.say(Say::done(asked));
        Ok(())
    }
}
