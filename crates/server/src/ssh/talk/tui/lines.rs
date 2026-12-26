use russh::Error;
use show::{Line, Page, Tone};
use tui::{Hint, Key, Tui};

use super::super::say::Say;
use super::Visit;
use super::view::{Items, hint};

/// A file is changed with the writer's own editor: the line that fetches it, and the one that sends it back.
impl Visit<'_> {
    /// The key for them, where what is shown is a file.
    pub(super) fn editable(&self) -> Option<Hint> {
        let file = self.shown.as_ref().and_then(|(_, found)| *found).is_some_and(|found| !found.folder);
        file.then_some(hint(Key::Char('e'), "e", "edit"))
    }

    /// Shows both over the file, and has their terminal copy one: the first, and pressed again the second. Pasted
    /// together they would run with no time between them to change anything.
    pub(super) async fn lines(&mut self) -> Result<(), Error> {
        if self.editable().is_none() {
            return Ok(());
        }
        let Some((path, _)) = self.shown.clone() else { return Ok(()) };
        // Looked at again before it is read anew. One that is gone is not, and that is said.
        let Some(found) = self.found(&path).filter(|found| !found.folder) else { return Ok(()) };
        self.shown = Some((path.clone(), Some(found)));
        let gate = &self.talk.say.gate;
        let (fetch, back) = (gate.bring(std::slice::from_ref(&path), None), gate.back(&path));
        let second = self.fetched;
        self.fetched = !second;
        let (copied, which) = if second { (&back, "sends it back") } else { (&fetch, "fetches it") };
        self.talk.say.reply(&Tui::copy(copied)).await?;
        let about = Tone::Quiet.say("fetch it, change it, send it back: e copies one line, then the other");
        // Lines to copy, so they are set in no further than the text, and have the whole width.
        let [first, then] = [&fetch, &back].map(|line| Line::from(Tone::Strong.say(line.clone())));
        let mut over = Some(Page::default().line(about).line(first).line(then).gap());
        // Where a warning is picked, one stays at its line: both go above that one, and else above it all.
        let at = match &self.items {
            Items::Fixes(fixes) => fixes.get(self.tui.pick()).and_then(|fix| fix.line),
            _ => None,
        };
        let file = self.file(&path, at, &mut over);
        let page = match over {
            Some(over) => over.then(file),
            None => file,
        };
        self.tui.beside(Some(page), self.hints(self.tui.pick()));
        self.tui.enter();
        self.tui.alone();
        self.tui.say(Say::done(format!("asked your terminal to copy the line that {which}").into()));
        Ok(())
    }
}
