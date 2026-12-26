use show::{Columns, Line, Page, Screen, Tone, glyph};

/// How every command of `ink` speaks to a terminal: what came of it, and what to do next, set as the server's pages are.
#[derive(Debug, Clone, Default)]
pub struct Told(Page);

impl Told {
    /// Something was done to `what`, with a few words about it.
    pub fn done(what: impl Into<String>, about: impl Into<String>) -> Self {
        let line = Line::from(Tone::Good.sign(glyph::DONE)).and(" ").and(Tone::Strong.say(what.into()));
        Self::default().line(line.and("  ").and(Tone::Quiet.say(about.into()))).gap()
    }

    /// With this line under it.
    pub fn line(self, line: impl Into<Line>) -> Self {
        Self(self.0.line(line))
    }

    /// With a blank line under it.
    pub fn gap(self) -> Self {
        Self(self.0.gap())
    }

    /// With these rows under it.
    pub fn rows(self, rows: Vec<[Line; 2]>) -> Self {
        Self(self.0.rows(Columns(rows)))
    }

    /// With what can be done now, each command and what it is for; nothing when there is none.
    pub fn next(self, steps: impl IntoIterator<Item = (String, &'static str)>) -> Self {
        self.under(Tone::Ink.say("next").into(), steps)
    }

    /// The same under a line of their own.
    pub fn under(self, head: Line, steps: impl IntoIterator<Item = (String, &'static str)>) -> Self {
        let row = |(command, why)| [Tone::Strong.say(command).into(), Tone::Quiet.say(why).into()];
        let rows: Vec<[Line; 2]> = steps.into_iter().map(row).collect();
        if rows.is_empty() {
            return self;
        }
        Self(self.0.line(head).under(Columns(rows)))
    }

    /// Writes it to standard error, a blank line over it.
    pub fn print(&self) {
        let screen = Screen::stderr();
        Screen::print(&format!("\n{}", self.0.draw(&screen)));
    }
}
