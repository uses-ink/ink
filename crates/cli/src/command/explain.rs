mod sample;

use clap::Args;
use model::{Code, Near, Severity};
use show::{Columns, Line, Page, Screen, Tone};
use strum::VariantArray as _;

use crate::error::Error;
use crate::reply;

#[derive(Debug, Args)]
pub struct Explain {
    /// A code from a report, like ink.link.missing; without one, all of them are listed.
    code: Option<String>,
}

impl Explain {
    pub fn run(self) -> exn::Result<(), Error> {
        let screen = Screen::stdout();
        let said = match &self.code {
            None => Self::all().draw(&screen),
            Some(typed) => {
                let near = || Near::of(typed, Code::VARIANTS);
                let code: Code = typed.parse().map_err(|_| Error::Code { code: typed.clone(), near: near() })?;
                Self::one(code).draw(&screen)
            }
        };
        reply::say(format_args!("{}", said.trim_end()))
    }

    fn tone(code: Code) -> Tone {
        match code.severity() {
            Severity::Note => Tone::Note,
            Severity::Warning => Tone::Odd,
        }
    }

    /// Every code and what a report says when several files have it.
    fn all() -> Page {
        let row = |&code: &Code| {
            let many = code.many().trim_end_matches('.');
            let mut letters = many.chars();
            let said = letters.next().map(|first| first.to_lowercase().chain(letters).collect::<String>());
            [Tone::Strong.say(code.to_string()).into(), Line::from(said.unwrap_or_default())]
        };
        let rows = Columns(Code::VARIANTS.iter().map(row).collect());
        let next = Line::from(Tone::Strong.say("ink explain <code>")).and(Tone::Quiet.say("  shows it and its fix"));
        Page::default().under(rows).line(next)
    }

    /// One code: what it means, a folder that gets it, the same put right, and what to do.
    fn one(code: Code) -> Page {
        let head = Line::from(Self::tone(code).say(format!("{}[{code}]", code.severity())));
        let page = Page::default().line(head).line(code.meaning().to_owned()).gap();
        let page = code.example().into_iter().fold(page, |page, example| {
            let page = if example.before.is_empty() {
                page
            } else {
                page.line(Tone::Ink.say("first")).under(sample::rows(&example.before))
            };
            let page = page.line(Tone::Ink.say("noted")).under(sample::rows(&example.bad));
            page.line(Tone::Ink.say("put right")).under(sample::rows(&example.good))
        });
        page.line(Line::from(Tone::Good.say("help")).and("  ").and(code.help().into_owned()))
    }
}
