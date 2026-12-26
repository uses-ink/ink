use unspliced::{Id, Render, html};

use super::launch;
use crate::docs::Docs;
use crate::drawing::Drawing;
use crate::front::hero::{name, screen};
use crate::generated::drawing;
use crate::sample::Sample;
use crate::sheet::class;
use crate::term::{Lines, copy, out};

/// A window of the visitor's computer, and a word below it.
pub struct Window {
    pub stage: Stage,
    pub caption: Caption,
}

/// What is in it.
pub enum Stage {
    /// Where a computer finds its programs.
    Launcher,
    Terminal(Lines),
    /// A terminal, and the page that was sent from it.
    Sent {
        said: Lines,
        at: String,
        page: String,
    },
}

/// What is below it.
pub enum Caption {
    Says(&'static str),
    /// Asks for the name of the visitor, once a script is there to hear it.
    Name,
    /// Asks for what the visitor would say, as `Name` does.
    Words,
}

impl Window {
    /// Itself on a page, with the way to the `next` step.
    pub fn shown(&self, next: Option<(Id<'static>, &'static str)>) -> impl Render {
        let dots: [&Drawing; 3] = [&drawing::RED, &drawing::YELLOW, &drawing::GREEN];
        let title = if matches!(self.stage, Stage::Launcher) { "your computer" } else { "terminal" };
        html! {
            figure.class::PANE data-scene="" {
                div.class::FACE data-face="" {
                    div.class::BAR {
                        @for dot in dots { (dot.shown(class::DOT)) }
                        span.class::TITLE { (title) }
                        @if let Some(lines) = self.lines() { (copy(lines)) }
                        button.class::COPY type="button" hidden data-again="" aria-label="play it again" { (drawing::AGAIN.shown(class::SHEETS)) }
                    }
                    div.class::STAGED data-stage="" data-who="" {
                        @if let Some(lines) = self.lines() { (out(lines)) } @else { (launch::launcher()) }
                        @if let Some((at, page)) = self.sent() {
                            div.class::PEEK data-bit="" data-rise="" {
                                span.class::ADDRESS { (at) }
                                (screen(page, "the page that was sent"))
                                (drawing::WINDOW.stretched(class::BEHIND))
                            }
                        }
                    }
                    (drawing::DESK.stretched(class::BEHIND))
                }
                figcaption.class::CAPTION {
                    (self.caption.shown())
                    @match next {
                        Some((id, name)) => { label.class::NEXT for=(id) { (name) (drawing::ARROW.shown(class::ONWARD)) } }
                        None => { a.class::NEXT href=(Docs::first()) { "your first post" (drawing::ARROW.shown(class::ONWARD)) } }
                    }
                }
            }
        }
    }

    /// Where the page is that was sent, and the page.
    fn sent(&self) -> Option<(&str, &str)> {
        match &self.stage {
            Stage::Sent { at, page, .. } => Some((at, page)),
            Stage::Launcher | Stage::Terminal(_) => None,
        }
    }

    fn lines(&self) -> Option<&Lines> {
        match &self.stage {
            Stage::Launcher => None,
            Stage::Terminal(lines) | Stage::Sent { said: lines, .. } => Some(lines),
        }
    }
}

impl Caption {
    /// The most letters it takes: a title and not a text, which stays on a line or two of the small window it is
    /// shown in.
    const LONGEST: usize = 28;
    const NAME: &str = "your name?";
    const WORDS: &str = "your words?";

    fn shown(&self) -> impl Render {
        html! {
            @match self {
                Self::Says(text) => { span { (*text) } }
                Self::Name => { span.class::ASK { (Self::NAME) (name(Self::NAME)) } }
                Self::Words => {
                    span.class::ASK {
                        (Self::WORDS)
                        input.class::NAME data-words="" data-ask="" hidden value=(Sample::WORDS) maxlength=(Self::LONGEST) aria-label=(Self::WORDS) autocomplete="off" spellcheck="false";
                    }
                }
            }
        }
    }
}
