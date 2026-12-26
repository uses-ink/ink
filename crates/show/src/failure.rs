mod cause;
mod known;
#[cfg(test)]
mod tests;

use std::marker::PhantomData;

use annotate_snippets::{Group, Level};
use exn::{Exn, Frame};
use model::{Blame, Coded, Excerpt, Filed, Visible};

use crate::excerpt;
use crate::screen::Screen;
use crate::{Tone, glyph};
use cause::Cause;

pub use known::Known;

/// Something that failed, told from where it went wrong: that is the headline, drawn on the text it is about;
/// what it kept from happening and what to do follow. `K` lists ink's own error types, which have codes.
pub struct Failure<'a, K> {
    cause: Cause<'a>,
    frame: &'a Frame,
    known: PhantomData<K>,
}

impl<'a, K: Known> Failure<'a, K> {
    /// Reads a failure.
    #[must_use]
    pub fn of<E: Coded + Send + Sync>(error: &'a Exn<E>) -> Self {
        let cause = Cause::of::<K>(error.frame(), &**error);
        Self { cause, frame: error.frame(), known: PhantomData }
    }

    /// Whose move it is.
    #[must_use]
    pub fn blame(&self) -> Blame {
        self.cause.head.blame()
    }

    /// The code of what went wrong.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.cause.head.code()
    }

    /// What went wrong, in a line.
    #[must_use]
    pub fn headline(&self) -> String {
        Self::sentence(self.cause.head, self.cause.why.first())
    }

    /// What to do about it.
    #[must_use]
    pub fn help(&self) -> String {
        self.cause.head.help()
    }

    /// Whether somewhere underneath, the disk had no more room.
    #[must_use]
    pub fn full(&self) -> bool {
        cause::full(self.frame)
    }

    /// What is wrong with the settings, where they are what stopped a build.
    #[must_use]
    pub fn bars(&self) -> Option<model::Code> {
        self.cause.head.bars()
    }

    /// The text it is about, if it is about one.
    #[must_use]
    pub fn excerpt(&self) -> Option<&Excerpt> {
        self.cause.head.excerpt()
    }

    /// Writes it to standard error as what stopped a command.
    pub fn print(&self) {
        Screen::print(&self.draw(Level::ERROR, &Screen::stderr()));
    }

    /// The same, drawn for `screen`.
    #[must_use]
    pub fn drawn(&self, screen: &Screen) -> String {
        self.draw(Level::ERROR, screen)
    }

    /// Writes it to standard error as something a command went on without.
    pub fn warn(&self) {
        Screen::print(&self.draw(Level::WARNING, &Screen::stderr()));
    }

    fn draw(&self, level: Level<'static>, screen: &Screen) -> String {
        let Cause { head, at, outer, why } = &self.cause;
        // Settings that hold a site back are told of in one line, in the same words by whoever draws the error, and then
        // where and what the parser says.
        let held = head.bars().and_then(|code| Filed::barred(code, head.excerpt()).held());
        let held = held.map(|held| format!("{} {held}\n\n", screen.tint(Tone::Bad, screen.sign(glyph::WRONG))));
        if let (Some(held), Some(excerpt)) = (&held, head.excerpt()) {
            let place = Group::with_level(level).element(excerpt::draw(excerpt));
            return format!("{held}{}\n", screen.render(&[place]));
        }
        let title = level.primary_title(Visible::of(&Self::sentence(*head, why.first()))).id(head.code());
        let mut group = Group::with_title(title);
        if let Some(excerpt) = head.excerpt() {
            group = group.element(excerpt::draw(excerpt));
        }
        // Where settings hold a site back, what that kept from happening is in the line above already.
        let said = held.is_some();
        for more in why.iter().skip(1).filter(|_| !said) {
            group = group.element(Level::NOTE.message(Visible::of(&format!("because {more}"))));
        }
        for branch in at.children().iter().filter(|_| at.children().len() > 1) {
            let (text, code) = Self::branch(branch);
            let code = code.map(|code| format!(" [{code}]")).unwrap_or_default();
            group = group.element(Level::NOTE.message(Visible::of(&format!("because {text}{code}"))));
        }
        for so in outer.iter().filter(|_| !said) {
            group = group.element(Level::NOTE.message(Visible::of(&format!("so {so}"))));
        }
        if self.blame() == Blame::Ink {
            group = group.element(Level::NOTE.message(format!("ink gave up at {}", at.location())));
        }
        let drawn = screen.render(&[group.element(Level::HELP.message(head.help()))]);
        format!("{}{drawn}\n", held.unwrap_or_default())
    }

    /// One of several causes, in one line.
    fn branch(frame: &Frame) -> (String, Option<&'static str>) {
        match K::coded(frame.error()) {
            Some(coded) => {
                let cause = Cause::of::<K>(frame, coded);
                (Self::sentence(cause.head, cause.why.first()), Some(cause.head.code()))
            }
            None => (cause::words(frame.error()), None),
        }
    }

    fn sentence(head: &dyn Coded, why: Option<&String>) -> String {
        why.map_or_else(|| head.to_string(), |why| format!("{head}: {why}"))
    }
}

impl<K> std::fmt::Debug for Failure<'_, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.frame.fmt(f)
    }
}
