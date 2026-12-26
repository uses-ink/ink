mod cell;
pub mod shown;
mod steps;

use std::borrow::Cow;

use site::Command;
use unspliced::{Class, Render, html};

use self::cell::Cell;
use crate::drawing::Drawing;
use crate::generated::drawing;
use crate::sheet::class;

/// What a terminal shows: lines of words, each word in a colour that tells what `ink` tells with it.
pub type Lines = Vec<Vec<(Word, Cow<'static, str>)>>;

/// What a terminal says when it waits for a command.
const PROMPT: &str = "$ ";

/// What a word tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    Plain,
    /// What a terminal says before a command, and no one types.
    Prompt,
    /// A command, in the colours commands have.
    Typed,
    /// An answer, which is typed too.
    Given,
    /// The key that takes what is proposed.
    Enter,
    /// Where an answer goes.
    Mark,
    /// The picture of a key, whose lines touch.
    Art,
    /// Something to look past at first.
    Quiet,
    /// Something came.
    Good,
    /// Something changed.
    Odd,
    /// Something went.
    Gone,
    /// An address.
    Link,
    /// A part of the little guy, whose letters no font of ours has.
    Drawn,
}

impl Word {
    fn class(self) -> Option<Class> {
        match self {
            Self::Plain | Self::Prompt | Self::Typed | Self::Given | Self::Enter | Self::Drawn => None,
            Self::Mark => Some(class::AIMED),
            Self::Art => Some(class::ART),
            Self::Quiet => Some(class::QUIET),
            Self::Good => Some(class::GOOD),
            Self::Odd => Some(class::ODD),
            Self::Gone => Some(class::GONE),
            Self::Link => Some(class::LINK),
        }
    }
}

/// A terminal with these lines in it, and a button that copies what is typed there, if anything is.
pub fn panel(shown: &Lines) -> impl Render {
    html! {
        figure.class::PANEL { (out(shown)) (copy(shown)) }
    }
}

/// What such a terminal says.
pub fn out(shown: &Lines) -> impl Render {
    html! { pre.class::OUT data-typed="" { (lines(shown)) } }
}

/// A command on a piece of paper.
pub fn command(text: &str, paper: &'static Drawing) -> impl Render {
    html! {
        div.class::COMMAND {
            (paper.stretched(class::BEHIND))
            code { (prompt()) (Command(text)) }
        }
    }
}

/// What stands before a command, for the eye alone: the sheet has its letters.
fn prompt() -> impl Render {
    html! { span.class::PROMPT aria-hidden="true" { } }
}

/// A button that copies the commands typed there, if any are.
pub fn copy(shown: &Lines) -> impl Render {
    let typed = shown.iter().flatten().filter(|(word, _)| *word == Word::Typed);
    let typed = typed.map(|(_, text)| text.as_ref()).collect::<Vec<_>>().join("\n");
    html! {
        @if !typed.is_empty() {
        button.class::COPY type="button" hidden data-copy=(typed) aria-label="copy the command" {
            (drawing::COPY.shown(class::SHEETS)) (drawing::CHECK.shown(class::DONE))
        }
        span.class::UNSEEN role="status" { }
        }
    }
}

/// The lines, coloured. Where the little guy stands beside words the two are columns, so that what does not fit goes on
/// beside him and not through him.
fn lines(lines: &Lines) -> impl Render {
    let guy = |line: &Vec<_>| line.iter().position(|(word, _)| *word == Word::Drawn);
    let parts: Vec<_> = lines.chunk_by(|one, other| guy(one).is_some() == guy(other).is_some()).collect();
    html! {
        @for part in &parts {
            @if part.iter().any(|line| guy(line).is_some()) {
                @let halves: Vec<_> = part.iter().map(|line| line.split_at(guy(line).map_or(0, |at| at + 1))).collect();
                span.class::BESIDE {
                    span { @for (his, _) in &halves { (row(his)) } }
                    span { @for (_, words) in &halves { (row(words)) } }
                }
            } @else {
                @for line in *part { (row(line)) }
            }
        }
    }
}

/// One of them. Each word is an element, for the script to show one after the other.
fn row(line: &[(Word, Cow<'static, str>)]) -> impl Render {
    html! {
        span.class::ROW data-line="" {
            @for (word, text) in line {
                @match word {
                    Word::Prompt => { (prompt()) }
                    Word::Typed => { (typed(Command(text))) }
                    Word::Given => { (typed(text.as_ref())) }
                    Word::Enter => { (enter()) }
                    Word::Drawn => { span { @for letter in text.chars() { (Cell(letter)) } } }
                    Word::Link => { (link(text)) }
                    word => { span class=[word.class()] { (text.as_ref()) } }
                }
            }
            "\n"
        }
    }
}

/// An address, which goes on in the next line after its scheme and not inside a name.
fn link(text: &str) -> impl Render {
    let (scheme, rest) = text.split_at(text.find("//").map_or(0, |at| at + 2));
    html! { span.class::LINK { (scheme) @if !scheme.is_empty() { wbr; } (rest) } }
}

/// Something that is typed, and the caret that goes before it as it is.
pub fn typed(text: impl Render) -> impl Render {
    html! {
        span.class::TYPED data-told="" { (text) }
        i.class::CARET data-caret="" { }
    }
}

/// The key that is pressed to go on.
pub fn enter() -> impl Render {
    html! {
        span.class::TAP data-press="" { (drawing::ENTER.shown(class::KEY)) span.class::UNSEEN { "enter" } }
    }
}
