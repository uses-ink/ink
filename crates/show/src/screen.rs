use std::io::Write as _;

use annotate_snippets::renderer::DecorStyle;
use annotate_snippets::{Group, Renderer};
use anstream::ColorChoice;
use anstream::stream::RawStream;
use anstyle_hyperlink::Hyperlink;
use model::Absolute;

use crate::glyph;
use crate::page::Space;
use crate::style::Tone;

/// What is drawn on: how wide it is, and whether it takes colour.
#[derive(Debug, Clone)]
pub struct Screen {
    renderer: Renderer,
    colour: bool,
    width: usize,
    /// Whether that is so, and not only taken for it.
    known: bool,
    /// Whether it has few letters beyond those of a keyboard.
    few: bool,
}

impl Screen {
    /// How wide what is no terminal is taken to be.
    pub const WIDTH: usize = 80;

    /// Standard error as it is: colour for a terminal, unless `NO_COLOR` or `TERM=dumb` say no.
    #[must_use]
    pub fn stderr() -> Self {
        Self::of(&std::io::stderr(), terminal_size::terminal_size_of(std::io::stderr()))
    }

    /// Standard output, likewise.
    #[must_use]
    pub fn stdout() -> Self {
        Self::of(&std::io::stdout(), terminal_size::terminal_size_of(std::io::stdout()))
    }

    fn of(stream: &impl RawStream, size: Option<(terminal_size::Width, terminal_size::Height)>) -> Self {
        let width = size.map(|(width, _)| usize::from(width.0));
        Self {
            known: width.is_some(),
            ..Self::new(anstream::AutoStream::choice(stream) != ColorChoice::Never, width.unwrap_or(Self::WIDTH))
        }
    }

    /// One without colour.
    #[must_use]
    pub fn plain() -> Self {
        Self::wide(false)
    }

    /// One nobody knows the width of. No line is broken for it.
    #[must_use]
    pub fn wide(colour: bool) -> Self {
        Self { known: false, ..Self::new(colour, Self::WIDTH) }
    }

    /// How long a line may be on it, when that is known.
    pub(crate) fn room(&self) -> Option<usize> {
        self.known.then_some(self.width)
    }

    /// One of this width.
    #[must_use]
    pub fn new(colour: bool, width: usize) -> Self {
        let renderer = Renderer::styled();
        let renderer = renderer
            .error(Tone::Bad.style())
            .warning(Tone::Odd.style().bold())
            .note(Tone::Note.style().bold())
            .help(Tone::Good.style().bold())
            .line_num(Tone::Quiet.style())
            .emphasis(Tone::Strong.style())
            .context(Tone::Quiet.style());
        // The styles above are for a screen that takes them.
        let renderer = if colour { renderer } else { Renderer::plain() };
        Self {
            renderer: renderer.decor_style(DecorStyle::Unicode).term_width(width),
            colour,
            width,
            known: true,
            few: false,
        }
    }

    /// The same one, with few letters beyond those of a keyboard: notes are drawn with those alone.
    #[must_use]
    pub fn with_few(self) -> Self {
        Self { renderer: self.renderer.decor_style(DecorStyle::Ascii), few: true, ..self }
    }

    /// What a page is set in to go on it.
    #[must_use]
    pub fn space(&self) -> Space {
        Space { width: self.width, few: self.few, blink: false }
    }

    /// `text` in a tone.
    #[must_use]
    pub fn tint(&self, tone: Tone, text: &str) -> String {
        if self.colour && !text.is_empty() {
            let style = tone.style();
            format!("{style}{text}{style:#}")
        } else {
            text.to_owned()
        }
    }

    /// Whether it has few letters beyond those of a keyboard.
    pub(crate) fn few(&self) -> bool {
        self.few
    }

    /// One of ink's own signs, as this screen has it.
    #[must_use]
    pub fn sign(&self, sign: &'static str) -> &'static str {
        if self.few { glyph::plain(sign) } else { sign }
    }

    /// `text`, which leads there. What takes no colour may show the address of a link as it is written, so it gets none.
    pub(crate) fn link(&self, url: &Absolute, text: String) -> String {
        if self.colour && !text.is_empty() {
            let link = Hyperlink::with_url(url);
            format!("{link}{text}{link:#}")
        } else {
            text
        }
    }

    /// Notes drawn on the lines they are about.
    pub(crate) fn render(&self, groups: &[Group<'_>]) -> String {
        self.renderer.render(groups)
    }

    /// A line across the screen that says `label`.
    #[must_use]
    pub fn rule(&self, label: &str) -> String {
        let room = self.width.min(Self::WIDTH);
        let used = label.chars().count() + 4;
        let dash = |count: usize| if self.few { "-" } else { "\u{2500}" }.repeat(count);
        self.tint(Tone::Quiet, &format!("{} {label} {}", dash(2), dash(room.saturating_sub(used))))
    }

    /// Writes to standard error what was drawn for it. Nobody is left to tell when that fails.
    pub fn print(text: &str) {
        let _ = anstream::stderr().write_all(text.as_bytes());
    }
}
